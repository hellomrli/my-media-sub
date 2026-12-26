use base64::{engine::general_purpose::STANDARD, Engine as _};
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

use crate::error::{AppError, Result};
use crate::instance_lock::LOCK_FILE_NAME;
use crate::jobs::Job;
use crate::models::{AutomationEvent, Notification, Settings, Subscription};
use crate::store::schema::{decode_store_json, StoreKind, CURRENT_SCHEMA_VERSION};
use crate::store::TelegramBotPersistentState;
use crate::utils::metrics::Metrics;
use crate::utils::{set_file_mode, unix_now, write_file_atomic};

const BACKUP_FORMAT_VERSION: u32 = 1;
const DEFAULT_RETENTION: usize = 7;
const MAX_FILES: usize = 4096;
const PENDING_RESTORE: &str = "restore-pending.json";

#[derive(Serialize, Deserialize)]
struct PendingRestore {
    archive: BackupArchive,
    snapshot: String,
    started: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupArchive {
    pub format: String,
    pub format_version: u32,
    pub app_version: String,
    pub schema_version: u32,
    pub created_at: i64,
    pub files: Vec<BackupFile>,
}

impl BackupArchive {
    fn restorable_files(&self) -> impl Iterator<Item = &BackupFile> {
        self.files
            .iter()
            .filter(|file| Path::new(&file.path) != Path::new(LOCK_FILE_NAME))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub content_base64: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupPreview {
    pub valid: bool,
    pub format_version: u32,
    pub app_version: String,
    pub schema_version: u32,
    pub created_at: i64,
    pub file_count: usize,
    pub total_bytes: u64,
    pub files: Vec<BackupFilePreview>,
    pub checks: Vec<BackupCheck>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupCheck {
    pub code: &'static str,
    pub label: &'static str,
    pub status: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupVerificationReport {
    pub backup: String,
    pub status: String,
    pub checked_at: i64,
    pub file_count: usize,
    pub restored_files: usize,
    pub total_bytes: u64,
    pub checks: Vec<BackupVerificationCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupVerificationCheck {
    pub code: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupFilePreview {
    pub path: String,
    pub size: u64,
    pub schema_version: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StoredBackup {
    pub name: String,
    pub size: u64,
    pub modified_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreResult {
    pub restored_files: usize,
    pub staged_files: usize,
    pub snapshot: String,
    pub restart_required: bool,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct BackupPolicy {
    pub interval: Duration,
    pub verification_interval: Duration,
    pub retention: usize,
    pub max_archive_bytes: u64,
    pub max_storage_bytes: u64,
    pub external_dir: Option<PathBuf>,
}

impl BackupPolicy {
    pub fn from_env() -> Self {
        Self {
            interval: Duration::from_secs(env_u64("BACKUP_INTERVAL_HOURS", 24) * 3600),
            verification_interval: Duration::from_secs(
                env_u64("BACKUP_VERIFY_INTERVAL_HOURS", 24) * 3600,
            ),
            retention: env_u64("BACKUP_RETENTION", DEFAULT_RETENTION as u64).clamp(1, 100) as usize,
            max_archive_bytes: env_u64("BACKUP_MAX_ARCHIVE_MB", 256) * 1024 * 1024,
            max_storage_bytes: env_u64("BACKUP_MAX_STORAGE_MB", 512) * 1024 * 1024,
            external_dir: std::env::var("BACKUP_EXTERNAL_DIR")
                .ok()
                .map(|value| PathBuf::from(value.trim()))
                .filter(|path| !path.as_os_str().is_empty()),
        }
    }
}

/// 只在阻塞线程池里执行的备份文件操作。
///
/// 独立成结构体是因为 `spawn_blocking` 要求 `'static`：它只携带
/// `data_dir` / `backup_dir` / `policy` / `metrics` 四个可克隆字段，
/// 不持有 `Arc<BackupService>`；阻塞任务在执行期间持有操作锁。
#[derive(Clone)]
struct BackupFsWorker {
    data_dir: PathBuf,
    backup_dir: PathBuf,
    policy: BackupPolicy,
    metrics: Arc<Metrics>,
}

impl BackupFsWorker {
    /// 写入一份新备份，验证成功后才轮换旧副本。
    ///
    /// 整个过程都是阻塞 IO（含读回整份归档、把每个文件写回磁盘并重算 SHA-256），
    /// 必须整体跑在阻塞线程池里。
    fn store_archive(&self, created_at: i64, label: &str, bytes: &[u8]) -> Result<StoredBackup> {
        let unique = uuid::Uuid::new_v4().simple().to_string();
        let name = format!("backup-{}-{}-{}.json", created_at, label, &unique[..8]);
        let path = self.backup_dir.join(&name);
        if bytes.len() as u64 > self.policy.max_storage_bytes {
            self.metrics.increment_backup_failure();
            return Err(AppError::RateLimited(format!(
                "单份备份超过存储预算：上限 {} MiB",
                self.policy.max_storage_bytes / 1024 / 1024
            )));
        }
        write_file_atomic(&path, bytes, 0o600)?;
        if let Err(error) = self.verify_path_locked(&path) {
            std::fs::remove_file(&path)?;
            self.metrics.increment_backup_failure();
            return Err(error);
        }
        prune_backups(
            &self.backup_dir,
            &name,
            self.policy.retention,
            self.policy.max_storage_bytes,
        )?;
        self.copy_external_locked(&name, bytes)?;
        if let Some(external_dir) = &self.policy.external_dir {
            prune_backups(external_dir, &name, self.policy.retention, u64::MAX)?;
        }
        self.metrics.increment_backup_success();
        stored_backup_from_path(&path)
    }

    fn verify_path_locked(&self, path: &Path) -> Result<BackupVerificationReport> {
        match self.verify_path_inner(path) {
            Ok(report) => {
                self.write_verification_report(&report)?;
                Ok(report)
            }
            Err(error) => {
                let report = BackupVerificationReport {
                    backup: path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("unknown")
                        .to_string(),
                    status: "failed".to_string(),
                    checked_at: unix_now(),
                    file_count: 0,
                    restored_files: 0,
                    total_bytes: 0,
                    checks: vec![BackupVerificationCheck {
                        code: "recoverability".to_string(),
                        status: "failed".to_string(),
                        message: error.to_string(),
                    }],
                };
                let _ = self.write_verification_report(&report);
                Err(error)
            }
        }
    }

    fn verify_path_inner(&self, path: &Path) -> Result<BackupVerificationReport> {
        let metadata = std::fs::metadata(path)
            .map_err(|error| AppError::Database(format!("读取待验证备份失败: {error}")))?;
        let encoded_limit = self.policy.max_archive_bytes.saturating_mul(2);
        if metadata.len() > encoded_limit {
            return Err(AppError::RateLimited(
                "备份文件超过可恢复性验证读取上限".to_string(),
            ));
        }
        let bytes = std::fs::read(path)
            .map_err(|error| AppError::Database(format!("读取待验证备份失败: {error}")))?;
        let archive: BackupArchive = serde_json::from_slice(&bytes)
            .map_err(|error| AppError::Validation(format!("备份 JSON 无效: {error}")))?;
        let preview = validate_archive(&archive, self.policy.max_archive_bytes)?;
        let verification_dir = self
            .backup_dir
            .join(format!(".verify-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&verification_dir)
            .map_err(|error| AppError::Database(format!("创建隔离验证目录失败: {error}")))?;
        let verification = (|| {
            let files = decode_archive_files(&archive)?;
            let restored_files = restore_files(&verification_dir, files)?;
            for file in archive.restorable_files() {
                let restored =
                    std::fs::read(verification_dir.join(&file.path)).map_err(|error| {
                        AppError::Database(format!("读取隔离恢复文件失败 {}: {error}", file.path))
                    })?;
                if restored.len() as u64 != file.size || sha256_hex(&restored) != file.sha256 {
                    return Err(AppError::Validation(format!(
                        "隔离恢复校验失败: {}",
                        file.path
                    )));
                }
            }
            Ok(restored_files)
        })();
        let _ = std::fs::remove_dir_all(&verification_dir);
        let restored_files = verification?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown")
            .to_string();
        let mut checks = preview
            .checks
            .iter()
            .map(|check| BackupVerificationCheck {
                code: check.code.to_string(),
                status: check.status.to_string(),
                message: check.message.clone(),
            })
            .collect::<Vec<_>>();
        checks.push(BackupVerificationCheck {
            code: "isolated_restore".to_string(),
            status: "passed".to_string(),
            message: format!("已在隔离目录恢复并重新校验 {restored_files} 个文件"),
        });
        let report = BackupVerificationReport {
            backup: name,
            status: "passed".to_string(),
            checked_at: unix_now(),
            file_count: preview.file_count,
            restored_files,
            total_bytes: preview.total_bytes,
            checks,
        };
        Ok(report)
    }

    fn write_verification_report(&self, report: &BackupVerificationReport) -> Result<()> {
        std::fs::create_dir_all(&self.backup_dir)
            .map_err(|error| AppError::Database(format!("创建备份目录失败: {error}")))?;
        write_file_atomic(
            &self.backup_dir.join("verification.json"),
            &serde_json::to_vec_pretty(report)?,
            0o600,
        )
    }

    fn copy_external_locked(&self, name: &str, bytes: &[u8]) -> Result<()> {
        let Some(external_dir) = &self.policy.external_dir else {
            return Ok(());
        };
        if external_dir.starts_with(&self.data_dir) {
            return Err(AppError::Validation(
                "BACKUP_EXTERNAL_DIR 必须位于 DATA_DIR 之外".to_string(),
            ));
        }
        if std::fs::symlink_metadata(external_dir)
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return Err(AppError::Validation(
                "BACKUP_EXTERNAL_DIR 不能是符号链接".to_string(),
            ));
        }
        std::fs::create_dir_all(external_dir)
            .map_err(|error| AppError::Database(format!("创建外部备份目录失败: {error}")))?;
        let path = external_dir.join(name);
        write_file_atomic(&path, bytes, 0o600)?;
        set_file_mode(&path, 0o600)?;
        Ok(())
    }
}

pub struct BackupService {
    data_dir: PathBuf,
    backup_dir: PathBuf,
    policy: BackupPolicy,
    operation_lock: Arc<Mutex<()>>,
    metrics: Arc<Metrics>,
}

impl BackupService {
    pub fn new(data_dir: impl Into<PathBuf>, metrics: Arc<Metrics>) -> Self {
        Self::with_policy(data_dir, metrics, BackupPolicy::from_env())
    }

    pub fn with_policy(
        data_dir: impl Into<PathBuf>,
        metrics: Arc<Metrics>,
        policy: BackupPolicy,
    ) -> Self {
        let data_dir = data_dir.into();
        let backup_dir = data_dir.join("backups");
        Self {
            data_dir,
            backup_dir,
            policy,
            operation_lock: Arc::new(Mutex::new(())),
            metrics,
        }
    }

    pub fn start(self: Arc<Self>) {
        if !self.policy.interval.is_zero() {
            let service = self.clone();
            // spawn_supervised：备份循环 panic 后不再重建意味着**备份永久停止**，
            // 这是自托管服务最危险的静默失败。
            crate::utils::spawn_supervised("定时备份", move || {
                let service = service.clone();
                async move {
                    let mut interval = tokio::time::interval(service.policy.interval);
                    interval.tick().await;
                    loop {
                        interval.tick().await;
                        if let Err(error) = service.create_stored_backup("scheduled").await {
                            tracing::error!(error = %error, "scheduled backup failed");
                        }
                    }
                }
            });
        }
        if !self.policy.verification_interval.is_zero() {
            let service = self.clone();
            crate::utils::spawn_supervised("备份可恢复性校验", move || {
                let service = service.clone();
                async move {
                    let mut interval = tokio::time::interval(service.policy.verification_interval);
                    loop {
                        interval.tick().await;
                        match service.verify_latest_stored_backup().await {
                            Ok(Some(report)) => {
                                tracing::info!(backup = %report.backup, restored_files = report.restored_files, "backup recoverability verified")
                            }
                            Ok(None) => tracing::info!(
                                "backup recoverability verification skipped: no stored backup"
                            ),
                            Err(error) => {
                                tracing::error!(error = %error, "backup recoverability verification failed")
                            }
                        }
                    }
                }
            });
        }
    }

    pub async fn export_archive(&self) -> Result<BackupArchive> {
        let data_dir = self.data_dir.clone();
        let max_bytes = self.policy.max_archive_bytes;
        tokio::task::spawn_blocking(move || build_archive(&data_dir, max_bytes))
            .await
            .map_err(|error| AppError::Internal(format!("备份任务异常退出: {error}")))?
    }

    /// 构造一个只含阻塞 IO 所需字段的 worker。
    fn fs_worker(&self) -> BackupFsWorker {
        BackupFsWorker {
            data_dir: self.data_dir.clone(),
            backup_dir: self.backup_dir.clone(),
            policy: self.policy.clone(),
            metrics: self.metrics.clone(),
        }
    }

    pub async fn create_stored_backup(&self, label: &str) -> Result<StoredBackup> {
        let guard = self.operation_lock.clone().lock_owned().await;
        let worker = self.fs_worker();
        let safe_label = sanitize_label(label);
        tokio::task::spawn_blocking(move || {
            let _guard = guard;
            let archive = build_archive(&worker.data_dir, worker.policy.max_archive_bytes)?;
            worker.store_archive(
                archive.created_at,
                &safe_label,
                &serde_json::to_vec_pretty(&archive)?,
            )
        })
        .await
        .map_err(|error| AppError::Internal(format!("备份任务异常退出: {error}")))?
    }

    pub async fn list_stored_backups(&self) -> Result<Vec<StoredBackup>> {
        let backup_dir = self.backup_dir.clone();
        tokio::task::spawn_blocking(move || list_backups(&backup_dir))
            .await
            .map_err(|error| AppError::Internal(format!("列出备份任务异常退出: {error}")))?
    }

    pub async fn preview(&self, archive: &BackupArchive) -> Result<BackupPreview> {
        self.preview_owned(archive.clone()).await
    }

    pub async fn preview_owned(&self, archive: BackupArchive) -> Result<BackupPreview> {
        let max_bytes = self.policy.max_archive_bytes;
        tokio::task::spawn_blocking(move || validate_archive(&archive, max_bytes))
            .await
            .map_err(|error| AppError::Internal(format!("预览备份任务异常退出: {error}")))?
    }

    pub async fn restore(
        &self,
        archive: &BackupArchive,
        confirmation: &str,
    ) -> Result<RestoreResult> {
        self.restore_owned(archive.clone(), confirmation).await
    }

    pub async fn restore_owned(
        &self,
        archive: BackupArchive,
        confirmation: &str,
    ) -> Result<RestoreResult> {
        if confirmation != "RESTORE DATA" {
            return Err(AppError::Validation(
                "恢复确认文本必须为 RESTORE DATA".to_string(),
            ));
        }
        let _guard = self.operation_lock.lock().await;
        let max_bytes = self.policy.max_archive_bytes;
        let archive = tokio::task::spawn_blocking(move || -> Result<BackupArchive> {
            validate_archive(&archive, max_bytes)?;
            Ok(archive)
        })
        .await
        .map_err(|error| AppError::Internal(format!("校验备份任务异常退出: {error}")))??;

        // Snapshot is created before any business file is replaced.
        let current = self.export_archive().await?;
        let data_dir = self.data_dir.clone();
        let backup_dir = self.backup_dir.clone();
        tokio::task::spawn_blocking(move || -> Result<RestoreResult> {
            let unique = uuid::Uuid::new_v4().simple().to_string();
            let snapshot_name = format!("backup-{}-pre-restore-{}.json", unix_now(), &unique[..8]);
            let snapshot_path = backup_dir.join(&snapshot_name);
            let snapshot_bytes = serde_json::to_vec_pretty(&current)
                .map_err(|error| AppError::Internal(format!("序列化恢复前快照失败: {error}")))?;
            write_file_atomic(&snapshot_path, &snapshot_bytes, 0o600)?;

            let restart_plan = serde_json::json!({
                "reason": "data_restore",
                "created_at": unix_now(),
                "snapshot": snapshot_name,
            });
            write_file_atomic(
                &data_dir.join("restart-required.json"),
                serde_json::to_vec_pretty(&restart_plan)?.as_slice(),
                0o600,
            )?;
            let staged_files = archive.restorable_files().count();
            // Never replace live Store files. Old workers may still persist their
            // snapshots until shutdown; apply the archive before loading any Store
            // in the next process instead.
            let pending = PendingRestore {
                archive,
                snapshot: snapshot_name.clone(),
                started: false,
            };
            write_file_atomic(
                &backup_dir.join(PENDING_RESTORE),
                &serde_json::to_vec(&pending)?,
                0o600,
            )?;
            Ok(RestoreResult {
                restored_files: 0,
                staged_files,
                snapshot: snapshot_name,
                restart_required: true,
                message:
                    "备份已校验并暂存；请重启服务，启动时将恢复备份。重启前的后续修改会被备份覆盖"
                        .to_string(),
            })
        })
        .await
        .map_err(|error| AppError::Internal(format!("暂存恢复任务异常退出: {error}")))?
    }

    /// Call only during startup, before constructing Stores, workers or routes.
    /// A failed/interrupted restore leaves the request on disk and prevents startup.
    pub async fn apply_pending_restore(&self) -> Result<()> {
        let data_dir = self.data_dir.clone();
        let backup_dir = self.backup_dir.clone();
        let max_bytes = self.policy.max_archive_bytes;
        let applied = tokio::task::spawn_blocking(move || -> Result<bool> {
            let path = backup_dir.join(PENDING_RESTORE);
            if !path.exists() {
                return Ok(false);
            }
            let mut pending: PendingRestore = serde_json::from_slice(&std::fs::read(&path)?)?;
            validate_archive(&pending.archive, max_bytes)?;
            if !pending.snapshot.starts_with("backup-") || pending.snapshot.contains(['/', '\\']) {
                return Err(AppError::Validation("恢复快照路径无效".to_string()));
            }
            let snapshot_path = backup_dir.join(&pending.snapshot);
            if !pending.started {
                // Include writes made while the old process was shutting down.
                let snapshot = build_archive(&data_dir, max_bytes)?;
                write_file_atomic(&snapshot_path, &serde_json::to_vec(&snapshot)?, 0o600)?;
                pending.started = true;
                write_file_atomic(&path, &serde_json::to_vec(&pending)?, 0o600)?;
            }
            let before: BackupArchive = serde_json::from_slice(&std::fs::read(snapshot_path)?)?;
            validate_archive(&before, max_bytes)?;
            let files = decode_archive_files(&pending.archive)?;
            if let Err(error) = restore_files(&data_dir, files) {
                restore_files(&data_dir, decode_archive_files(&before)?)?;
                let original_paths: HashSet<_> = before
                    .restorable_files()
                    .map(|file| Path::new(&file.path))
                    .collect();
                for file in pending.archive.restorable_files() {
                    if !original_paths.contains(Path::new(&file.path)) {
                        let destination = data_dir.join(&file.path);
                        if destination.is_file() {
                            reject_symlink_ancestors(&data_dir, Path::new(&file.path))?;
                            std::fs::remove_file(destination)?;
                        }
                    }
                }
                return Err(error);
            }
            std::fs::remove_file(path)?;
            let _ = std::fs::remove_file(data_dir.join("restart-required.json"));
            Ok(true)
        })
        .await
        .map_err(|error| AppError::Internal(format!("恢复任务异常退出: {error}")))??;
        if applied {
            self.metrics.increment_restore_success();
        }
        Ok(())
    }

    pub async fn verify_latest_stored_backup(&self) -> Result<Option<BackupVerificationReport>> {
        let guard = self.operation_lock.clone().lock_owned().await;
        let worker = self.fs_worker();
        // 校验会读回整份归档、把每个文件写回磁盘并重算 SHA-256，是纯阻塞工作。
        tokio::task::spawn_blocking(move || -> Result<Option<BackupVerificationReport>> {
            let _guard = guard;
            let Some(backup) = list_backups(&worker.backup_dir)?.into_iter().next() else {
                return Ok(None);
            };
            let path = worker.backup_dir.join(backup.name);
            worker.verify_path_locked(&path).map(Some)
        })
        .await
        .map_err(|error| AppError::Internal(format!("备份校验任务异常退出: {error}")))?
    }

    pub async fn latest_verification(&self) -> Result<Option<BackupVerificationReport>> {
        let path = self.backup_dir.join("verification.json");
        match tokio::fs::read(path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|error| AppError::Database(format!("读取备份验证报告失败: {error}"))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(AppError::Database(format!("读取备份验证报告失败: {error}"))),
        }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn policy(&self) -> &BackupPolicy {
        &self.policy
    }
}

fn build_archive(data_dir: &Path, max_bytes: u64) -> Result<BackupArchive> {
    std::fs::create_dir_all(data_dir)
        .map_err(|error| AppError::Database(format!("创建数据目录失败: {error}")))?;
    let mut paths = Vec::new();
    collect_files(data_dir, data_dir, &mut paths)?;
    paths.sort();
    if paths.len() > MAX_FILES {
        return Err(AppError::Validation(format!(
            "数据文件过多，最多允许 {MAX_FILES} 个"
        )));
    }
    let mut total = 0u64;
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        let relative = path.strip_prefix(data_dir).map_err(|_| {
            AppError::Validation(format!("文件不在 DATA_DIR 内: {}", path.display()))
        })?;
        let relative = safe_relative_path(relative)?;
        let bytes = std::fs::read(&path).map_err(|error| {
            AppError::Database(format!("读取 {} 失败: {error}", path.display()))
        })?;
        total = total.saturating_add(bytes.len() as u64);
        if total > max_bytes {
            return Err(AppError::RateLimited(format!(
                "备份内容超过 {} MiB 上限",
                max_bytes / 1024 / 1024
            )));
        }
        files.push(BackupFile {
            path: relative,
            size: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
            content_base64: STANDARD.encode(bytes),
        });
    }
    Ok(BackupArchive {
        format: "my-media-sub-backup".to_string(),
        format_version: BACKUP_FORMAT_VERSION,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        schema_version: CURRENT_SCHEMA_VERSION,
        created_at: unix_now(),
        files,
    })
}

fn collect_files(root: &Path, current: &Path, result: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(current).map_err(|error| {
        AppError::Database(format!("读取目录 {} 失败: {error}", current.display()))
    })? {
        let entry =
            entry.map_err(|error| AppError::Database(format!("读取目录项失败: {error}")))?;
        let path = entry.path();
        if current == root && entry.file_name() == LOCK_FILE_NAME {
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|error| AppError::Database(format!("读取文件类型失败: {error}")))?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if path == root.join("backups") {
                continue;
            }
            collect_files(root, &path, result)?;
        } else if file_type.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".tmp") && name != "restart-required.json" {
                result.push(path);
            }
        }
    }
    Ok(())
}

fn validate_archive(archive: &BackupArchive, max_bytes: u64) -> Result<BackupPreview> {
    if archive.format != "my-media-sub-backup" || archive.format_version != BACKUP_FORMAT_VERSION {
        return Err(AppError::Validation("不支持的备份格式或版本".to_string()));
    }
    if archive.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(AppError::Validation(format!(
            "备份 schema {} 高于当前支持版本 {}",
            archive.schema_version, CURRENT_SCHEMA_VERSION
        )));
    }
    if archive.files.len() > MAX_FILES {
        return Err(AppError::Validation("备份文件数量超过安全上限".to_string()));
    }
    let mut seen = HashSet::new();
    let mut total = 0u64;
    let mut previews = Vec::new();
    for file in &archive.files {
        let relative = safe_relative_path(Path::new(&file.path))?;
        if !seen.insert(relative.clone()) {
            return Err(AppError::Validation(format!(
                "备份包含重复路径: {relative}"
            )));
        }
        let bytes = STANDARD
            .decode(&file.content_base64)
            .map_err(|_| AppError::Validation(format!("备份文件 Base64 无效: {relative}")))?;
        if bytes.len() as u64 != file.size || sha256_hex(&bytes) != file.sha256 {
            return Err(AppError::Validation(format!(
                "备份文件校验失败: {relative}"
            )));
        }
        total = total.saturating_add(file.size);
        if total > max_bytes {
            return Err(AppError::RateLimited(
                "备份内容超过恢复安全上限".to_string(),
            ));
        }
        let schema_version = validate_store_file(&relative, &bytes)?;
        previews.push(BackupFilePreview {
            path: relative,
            size: file.size,
            schema_version,
        });
    }
    let mut checks = vec![
        BackupCheck {
            code: "format",
            label: "格式版本",
            status: "passed",
            message: format!("备份格式 v{} 可读取", archive.format_version),
        },
        BackupCheck {
            code: "schema",
            label: "Schema 兼容",
            status: "passed",
            message: format!("Store schema v{} 受支持", archive.schema_version),
        },
        BackupCheck {
            code: "paths",
            label: "安全路径",
            status: "passed",
            message: format!("{} 个路径均为唯一安全相对路径", archive.files.len()),
        },
        BackupCheck {
            code: "hashes",
            label: "内容校验",
            status: "passed",
            message: format!("SHA-256、Base64 与大小校验通过，共 {total} 字节"),
        },
        BackupCheck {
            code: "store_data",
            label: "业务 Store",
            status: "passed",
            message: "已验证已知 Store 的 JSON、UTF-8 与数据模型".to_string(),
        },
    ];
    let mut warnings = Vec::new();
    if seen.contains(LOCK_FILE_NAME) {
        warnings.push("旧版归档中的实例锁不会恢复".to_string());
    }
    if !seen.contains("settings.json") {
        warnings.push("备份不包含 settings.json，将保留当前设置".to_string());
        checks.push(BackupCheck {
            code: "settings",
            label: "设置文件",
            status: "warning",
            message: "未包含 settings.json；恢复时会保留当前设置".to_string(),
        });
    } else {
        checks.push(BackupCheck {
            code: "settings",
            label: "设置文件",
            status: "passed",
            message: "包含 settings.json".to_string(),
        });
    }
    Ok(BackupPreview {
        valid: true,
        format_version: archive.format_version,
        app_version: archive.app_version.clone(),
        schema_version: archive.schema_version,
        created_at: archive.created_at,
        file_count: archive.files.len(),
        total_bytes: total,
        files: previews,
        checks,
        warnings,
    })
}

fn validate_store_file(path: &str, bytes: &[u8]) -> Result<Option<u32>> {
    let content = std::str::from_utf8(bytes)
        .map_err(|_| AppError::Validation(format!("JSON 文件不是 UTF-8: {path}")))?;
    let kind = match path {
        "settings.json" => decode_store_json::<Settings>(content, StoreKind::Settings).map(|_| ()),
        "subscriptions.json" => {
            decode_store_json::<Vec<Subscription>>(content, StoreKind::Subscriptions).map(|_| ())
        }
        "notifications.json" => {
            decode_store_json::<Vec<Notification>>(content, StoreKind::Notifications).map(|_| ())
        }
        "jobs.json" | "jobs.archive.json" => {
            decode_store_json::<Vec<Job>>(content, StoreKind::Jobs).map(|_| ())
        }
        "automation_events.json" => {
            decode_store_json::<Vec<AutomationEvent>>(content, StoreKind::AutomationEvents)
                .map(|_| ())
        }
        "telegram_bot.json" => {
            decode_store_json::<TelegramBotPersistentState>(content, StoreKind::TelegramBot)
                .map(|_| ())
        }
        _ => return Ok(None),
    };
    kind.map_err(|error| AppError::Validation(format!("{path} schema 校验失败: {error}")))?;
    let value: serde_json::Value = serde_json::from_str(content)?;
    Ok(value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .or(Some(0)))
}

fn decode_archive_files(archive: &BackupArchive) -> Result<Vec<(String, Vec<u8>)>> {
    archive
        .restorable_files()
        .map(|file| {
            let path = safe_relative_path(Path::new(&file.path))?;
            let bytes = STANDARD
                .decode(&file.content_base64)
                .map_err(|_| AppError::Validation(format!("备份文件 Base64 无效: {path}")))?;
            Ok((path, bytes))
        })
        .collect()
}

fn restore_files(data_dir: &Path, files: Vec<(String, Vec<u8>)>) -> Result<usize> {
    let mut restored = 0;
    for (relative, bytes) in files {
        let path = data_dir.join(&relative);
        if !path.starts_with(data_dir) {
            return Err(AppError::Validation(format!("恢复路径越界: {relative}")));
        }
        reject_symlink_ancestors(data_dir, Path::new(&relative))?;
        write_file_atomic(&path, &bytes, 0o600)?;
        restored += 1;
    }
    Ok(restored)
}

fn reject_symlink_ancestors(data_dir: &Path, relative: &Path) -> Result<()> {
    let mut current = data_dir.to_path_buf();
    for component in relative.components() {
        if let Component::Normal(part) = component {
            current.push(part);
            if let Ok(metadata) = std::fs::symlink_metadata(&current) {
                if metadata.file_type().is_symlink() {
                    return Err(AppError::Validation(format!(
                        "恢复路径包含符号链接: {}",
                        current.display()
                    )));
                }
            }
        }
    }
    Ok(())
}

fn safe_relative_path(path: &Path) -> Result<String> {
    if path.as_os_str().is_empty() || path.is_absolute() {
        return Err(AppError::Validation(
            "备份路径必须是非空相对路径".to_string(),
        ));
    }
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let part = part
                    .to_str()
                    .ok_or_else(|| AppError::Validation("备份路径必须是 UTF-8".to_string()))?;
                if part.is_empty() || part.contains(['/', '\\']) {
                    return Err(AppError::Validation("备份路径包含非法字符".to_string()));
                }
                parts.push(part);
            }
            _ => return Err(AppError::Validation("备份路径包含路径穿越".to_string())),
        }
    }
    let relative = parts.join("/");
    if parts.first().is_some_and(|part| *part == "backups") || relative == "restart-required.json" {
        return Err(AppError::Validation(format!(
            "备份路径使用保留位置: {relative}"
        )));
    }
    Ok(relative)
}

fn list_backups(backup_dir: &Path) -> Result<Vec<StoredBackup>> {
    if !backup_dir.exists() {
        return Ok(Vec::new());
    }
    let mut backups = Vec::new();
    for entry in std::fs::read_dir(backup_dir)
        .map_err(|error| AppError::Database(format!("读取备份目录失败: {error}")))?
    {
        let entry =
            entry.map_err(|error| AppError::Database(format!("读取备份项失败: {error}")))?;
        if entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
            && entry.file_name().to_string_lossy().starts_with("backup-")
            && entry.file_name().to_string_lossy().ends_with(".json")
        {
            backups.push(stored_backup_from_path(&entry.path())?);
        }
    }
    backups.sort_by(|left, right| {
        right
            .modified_at
            .cmp(&left.modified_at)
            .then_with(|| right.name.cmp(&left.name))
    });
    Ok(backups)
}

fn stored_backup_from_path(path: &Path) -> Result<StoredBackup> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| AppError::Database(format!("读取备份元数据失败: {error}")))?;
    Ok(StoredBackup {
        name: path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| AppError::Database("备份文件名不是 UTF-8".to_string()))?
            .to_string(),
        size: metadata.len(),
        modified_at: metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default(),
    })
}

fn prune_backups(backup_dir: &Path, newest: &str, retention: usize, max_bytes: u64) -> Result<()> {
    let backups = list_backups(backup_dir)?;
    let mut count = backups.len();
    let mut total = backups.iter().map(|backup| backup.size).sum::<u64>();
    for backup in backups
        .into_iter()
        .rev()
        .filter(|backup| backup.name != newest)
    {
        if count <= retention && total <= max_bytes {
            break;
        }
        std::fs::remove_file(backup_dir.join(backup.name))
            .map_err(|error| AppError::Database(format!("删除过期备份失败: {error}")))?;
        count -= 1;
        total -= backup.size;
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    digest(&SHA256, bytes)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn sanitize_label(label: &str) -> String {
    let label: String = label
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
        .take(32)
        .collect();
    if label.is_empty() {
        "manual".to_string()
    } else {
        label
    }
}

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::metrics::Metrics;

    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "my-media-sub-backup-{name}-{}",
            uuid::Uuid::new_v4()
        ))
    }

    fn service(dir: &Path) -> BackupService {
        BackupService::with_policy(
            dir,
            Arc::new(Metrics::default()),
            BackupPolicy {
                interval: Duration::ZERO,
                verification_interval: Duration::ZERO,
                retention: 2,
                max_archive_bytes: 1024 * 1024,
                max_storage_bytes: 4 * 1024 * 1024,
                external_dir: None,
            },
        )
    }

    fn legacy_lock_entry() -> BackupFile {
        let bytes = b"old pid\n";
        BackupFile {
            path: LOCK_FILE_NAME.into(),
            size: bytes.len() as u64,
            sha256: sha256_hex(bytes),
            content_base64: STANDARD.encode(bytes),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn legacy_archive_restores_business_files_without_replacing_the_instance_lock() {
        use crate::instance_lock::InstanceLock;
        use std::os::unix::fs::MetadataExt;

        let dir = temp_dir("legacy-lock");
        let lock = InstanceLock::acquire(&dir).unwrap();
        let inode = std::fs::metadata(lock.path()).unwrap().ino();
        let service = service(&dir);
        std::fs::write(dir.join("notes.txt"), "archived").unwrap();
        let mut archive = service.export_archive().await.unwrap();
        assert_eq!(archive.files.len(), 1);
        assert_eq!(archive.files[0].path, "notes.txt");
        archive.files.insert(0, legacy_lock_entry());
        let stored = service.backup_dir.join("backup-legacy.json");
        write_file_atomic(&stored, &serde_json::to_vec(&archive).unwrap(), 0o600).unwrap();
        let report = service
            .verify_latest_stored_backup()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(report.restored_files, 1);
        std::fs::write(dir.join("notes.txt"), "live").unwrap();
        assert_eq!(
            service
                .restore(&archive, "RESTORE DATA")
                .await
                .unwrap()
                .staged_files,
            1
        );
        service.apply_pending_restore().await.unwrap();
        assert_eq!(std::fs::read(dir.join("notes.txt")).unwrap(), b"archived");
        assert_eq!(std::fs::metadata(lock.path()).unwrap().ino(), inode);
        assert!(InstanceLock::acquire(&dir).is_err());
        drop(lock);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn archive_round_trip_previews_and_restores() {
        let dir = temp_dir("round-trip");
        std::fs::create_dir_all(&dir).unwrap();
        let settings = serde_json::json!({"schema_version":1,"data":Settings::default()});
        std::fs::write(
            dir.join("settings.json"),
            serde_json::to_vec(&settings).unwrap(),
        )
        .unwrap();
        std::fs::write(dir.join("notes.txt"), b"before").unwrap();
        let service = service(&dir);
        let archive = service.export_archive().await.unwrap();
        let preview = service.preview(&archive).await.unwrap();
        assert!(preview.valid);
        assert_eq!(preview.file_count, 2);
        assert!(preview.checks.iter().all(|check| check.status == "passed"));

        std::fs::write(dir.join("notes.txt"), b"after").unwrap();
        let restored = service.restore(&archive, "RESTORE DATA").await.unwrap();
        assert!(restored.restart_required);
        assert_eq!(restored.restored_files, 0);
        assert_eq!(restored.staged_files, 2);
        assert_eq!(std::fs::read(dir.join("notes.txt")).unwrap(), b"after");
        // The live process can still write during shutdown; the archive is
        // applied only before the next process loads its in-memory Stores.
        std::fs::write(dir.join("notes.txt"), b"last live write").unwrap();
        service.apply_pending_restore().await.unwrap();
        assert_eq!(std::fs::read(dir.join("notes.txt")).unwrap(), b"before");
        assert!(dir.join("backups").join(restored.snapshot).exists());
        assert!(!dir.join("backups").join(PENDING_RESTORE).exists());
        service.apply_pending_restore().await.unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn failed_startup_restore_rolls_back_and_keeps_the_pending_archive() {
        let dir = temp_dir("startup-failure");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(LOCK_FILE_NAME), b"live pid").unwrap();
        for name in ["a.txt", "m.txt", "z.txt"] {
            std::fs::write(dir.join(name), b"archived").unwrap();
        }
        let service = service(&dir);
        let mut archive = service.export_archive().await.unwrap();
        archive.files.insert(0, legacy_lock_entry());
        std::fs::write(dir.join("a.txt"), b"live").unwrap();
        std::fs::remove_file(dir.join("m.txt")).unwrap();
        std::fs::remove_file(dir.join("z.txt")).unwrap();
        std::fs::create_dir(dir.join("z.txt")).unwrap();
        service.restore(&archive, "RESTORE DATA").await.unwrap();
        assert!(service.apply_pending_restore().await.is_err());
        assert_eq!(
            std::fs::read(dir.join(LOCK_FILE_NAME)).unwrap(),
            b"live pid"
        );
        assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"live");
        assert!(!dir.join("m.txt").exists());
        assert!(dir.join("backups").join(PENDING_RESTORE).exists());
        std::fs::remove_dir(dir.join("z.txt")).unwrap();
        service.apply_pending_restore().await.unwrap();
        assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"archived");
        assert_eq!(std::fs::read(dir.join("z.txt")).unwrap(), b"archived");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn rejects_path_traversal_and_tampered_content() {
        let dir = temp_dir("unsafe");
        let service = service(&dir);
        let mut archive = BackupArchive {
            format: "my-media-sub-backup".into(),
            format_version: 1,
            app_version: "test".into(),
            schema_version: 1,
            created_at: 1,
            files: vec![BackupFile {
                path: "../escape.json".into(),
                size: 2,
                sha256: sha256_hex(b"{}"),
                content_base64: STANDARD.encode(b"{}"),
            }],
        };
        assert!(service
            .preview(&archive)
            .await
            .unwrap_err()
            .to_string()
            .contains("路径穿越"));
        archive.files[0].path = "safe.json".into();
        archive.files[0].sha256 = "wrong".into();
        assert!(service
            .preview(&archive)
            .await
            .unwrap_err()
            .to_string()
            .contains("校验失败"));
    }

    #[tokio::test]
    async fn stored_backup_is_verified_by_isolated_restore() {
        let dir = temp_dir("verification");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), b"recoverable").unwrap();
        let service = service(&dir);
        let backup = service.create_stored_backup("manual").await.unwrap();
        let report = service.latest_verification().await.unwrap().unwrap();
        assert_eq!(report.backup, backup.name);
        assert_eq!(report.status, "passed");
        assert_eq!(report.restored_files, 1);
        assert!(report
            .checks
            .iter()
            .any(|check| check.code == "isolated_restore"));
        assert!(!std::fs::read_dir(dir.join("backups"))
            .unwrap()
            .any(|entry| entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".verify-")));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn failed_periodic_verification_persists_a_failed_report() {
        let dir = temp_dir("verification-failure");
        std::fs::create_dir_all(dir.join("backups")).unwrap();
        std::fs::write(dir.join("backups/backup-1-broken.json"), b"not-json").unwrap();
        let service = service(&dir);
        assert!(service.verify_latest_stored_backup().await.is_err());
        let report = service.latest_verification().await.unwrap().unwrap();
        assert_eq!(report.status, "failed");
        assert_eq!(report.checks[0].status, "failed");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn verified_backup_is_copied_to_external_directory() {
        let dir = temp_dir("external-source");
        let external = temp_dir("external-target");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), b"offsite").unwrap();
        let service = BackupService::with_policy(
            &dir,
            Arc::new(Metrics::default()),
            BackupPolicy {
                interval: Duration::ZERO,
                verification_interval: Duration::ZERO,
                retention: 2,
                max_archive_bytes: 1024 * 1024,
                max_storage_bytes: 4 * 1024 * 1024,
                external_dir: Some(external.clone()),
            },
        );
        let backup = service.create_stored_backup("manual").await.unwrap();
        assert!(external.join(backup.name).is_file());
        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(external);
    }

    #[tokio::test]
    async fn failed_rotation_preserves_the_last_verified_backup() {
        let dir = temp_dir("rotation-failure");
        std::fs::create_dir_all(&dir).unwrap();
        let notes = dir.join("notes.txt");
        std::fs::write(&notes, vec![b'a'; 512]).unwrap();
        let mut service = service(&dir);
        service.policy.retention = 1;
        let first = service.create_stored_backup("good").await.unwrap();
        service.policy.max_storage_bytes = first.size * 2 - 1;
        std::fs::write(&notes, vec![b'b'; first.size as usize * 2]).unwrap();
        assert!(matches!(
            service.create_stored_backup("oversize").await,
            Err(AppError::RateLimited(_))
        ));
        assert!(service.backup_dir.join(&first.name).is_file());
        std::fs::write(&notes, vec![b'b'; 512]).unwrap();
        std::fs::write(dir.join("jobs.json"), "not JSON").unwrap();
        assert!(matches!(
            service.create_stored_backup("invalid").await,
            Err(AppError::Validation(_))
        ));
        let remaining = service.list_stored_backups().await.unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].name, first.name);
        assert_eq!(
            service
                .verify_latest_stored_backup()
                .await
                .unwrap()
                .unwrap()
                .status,
            "passed"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn rotation_keeps_the_verified_replacement_within_the_byte_budget() {
        let dir = temp_dir("rotation-budget");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), "before").unwrap();
        let mut service = service(&dir);
        let first = service.create_stored_backup("z").await.unwrap();
        service.policy.max_storage_bytes = first.size * 2 - 1;
        std::fs::write(dir.join("notes.txt"), "after!").unwrap();
        let next = service.create_stored_backup("a").await.unwrap();
        let remaining = service.list_stored_backups().await.unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].name, next.name);
        assert!(next.size <= service.policy.max_storage_bytes);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn retention_keeps_latest_backups() {
        let dir = temp_dir("retention");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), b"data").unwrap();
        let service = service(&dir);
        for index in 0..3 {
            service
                .create_stored_backup(&format!("manual-{index}"))
                .await
                .unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(service.list_stored_backups().await.unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }
}

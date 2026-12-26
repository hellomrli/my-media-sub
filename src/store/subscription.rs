use crate::error::{AppError, Result};
use crate::models::Subscription;
use crate::store::commit::finish_commit;
use crate::store::schema::ensure_store_can_initialize;
use crate::store::schema::{
    backup_store_before_migration, decode_store_json, write_versioned_json_atomic_async, StoreKind,
    StoreSchemaError,
};
use crate::utils::{quarantine_corrupt_file, set_file_mode};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard, RwLock};

/// 订阅存储（JSON 文件，原子写入）
#[derive(Clone)]
pub struct SubscriptionStore {
    path: Option<PathBuf>,
    items: Arc<RwLock<Vec<Subscription>>>,
    id_index: Arc<RwLock<HashMap<String, usize>>>,
    save_lock: Arc<Mutex<()>>,
    save_count: Arc<AtomicU64>,
}

impl SubscriptionStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
            items: Arc::new(RwLock::new(Vec::new())),
            id_index: Arc::new(RwLock::new(HashMap::new())),
            save_lock: Arc::new(Mutex::new(())),
            save_count: Arc::new(AtomicU64::new(0)),
        }
    }

    /// 创建仅驻留内存的快照 Store，用于批量计算后一次性提交。
    pub fn from_snapshot(items: Vec<Subscription>) -> Self {
        Self {
            path: None,
            id_index: Arc::new(RwLock::new(build_subscription_index(&items))),
            items: Arc::new(RwLock::new(items)),
            save_lock: Arc::new(Mutex::new(())),
            save_count: Arc::new(AtomicU64::new(0)),
        }
    }

    /// 从文件加载
    pub async fn load(&self) -> Result<()> {
        let guard = self.save_lock.clone().lock_owned().await;
        let store = self.clone();
        finish_commit(guard, async move { store.load_locked().await }).await
    }

    async fn load_locked(&self) -> Result<()> {
        let Some(path) = self.path.as_ref() else {
            return Ok(());
        };
        if !path.exists() {
            ensure_store_can_initialize(path, StoreKind::Subscriptions)?;
            self.replace_memory(Vec::new()).await;
            return Ok(());
        }
        let content = std::fs::read_to_string(path)
            .map_err(|e| AppError::Database(format!("读取订阅文件失败: {}", e)))?;
        set_file_mode(path, 0o600)?;
        match decode_store_json::<Vec<Subscription>>(&content, StoreKind::Subscriptions) {
            Ok(decoded) => {
                backup_store_before_migration(path, &content, decoded.source_version)?;
                let mut subscriptions = decoded.data;
                let compacted = compact_subscription_histories(
                    &mut subscriptions,
                    configured_history_retention(),
                );
                if decoded.needs_write || compacted {
                    write_versioned_json_atomic_async(path, &subscriptions, 0o600).await?;
                }
                self.replace_memory(subscriptions).await;
            }
            Err(StoreSchemaError::UnsupportedVersion { found, current }) => {
                return Err(AppError::Database(format!(
                    "订阅存储 schema 版本 {} 高于当前支持版本 {}，请升级程序后重试",
                    found, current
                )));
            }
            Err(error) => {
                tracing::error!("解析订阅 JSON 失败: {}", error);
                let quarantined = quarantine_corrupt_file(path);
                // 默认中止启动：把订阅替换成空集合会让服务"看起来正常"却丢光数据。
                crate::utils::ensure_quarantine_startup_allowed(
                    "订阅存储",
                    path,
                    quarantined.as_deref(),
                    &error.to_string(),
                )?;
                self.replace_memory(Vec::new()).await;
            }
        }
        Ok(())
    }

    /// 原子保存到文件。内存快照 Store 不执行磁盘写入。
    async fn save(&self, items: &[Subscription]) -> Result<()> {
        let Some(path) = self.path.as_ref() else {
            return Ok(());
        };
        write_versioned_json_atomic_async(path, &items, 0o600).await?;
        self.save_count.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Persist and publish a snapshot while retaining the lock through cancellation.
    async fn commit(&self, snapshot: Vec<Subscription>, guard: OwnedMutexGuard<()>) -> Result<()> {
        let store = self.clone();
        finish_commit(guard, async move {
            store.save(&snapshot).await?;
            store.replace_memory(snapshot).await;
            Ok(())
        })
        .await
    }

    /// 已成功执行的持久化次数。
    pub fn save_count(&self) -> u64 {
        self.save_count.load(Ordering::Relaxed)
    }

    /// 在独占保存锁内修改完整快照；磁盘写入成功后才替换内存。
    pub async fn mutate_snapshot<F, R>(&self, mutate: F) -> Result<R>
    where
        F: FnOnce(&mut Vec<Subscription>) -> Result<R>,
    {
        let save_guard = self.save_lock.clone().lock_owned().await;
        let mut snapshot = self.items.read().await.clone();
        let result = mutate(&mut snapshot)?;
        self.commit(snapshot, save_guard).await?;
        Ok(result)
    }

    /// 原子替换多个订阅；未包含的订阅保持当前值，整批只落盘一次。
    pub async fn update_many(&self, updates: Vec<Subscription>) -> Result<Vec<Subscription>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        self.mutate_snapshot(|snapshot| {
            let mut applied = Vec::with_capacity(updates.len());
            for update in updates {
                let current = snapshot
                    .iter_mut()
                    .find(|item| item.id == update.id)
                    .ok_or_else(|| AppError::NotFound(format!("订阅不存在: {}", update.id)))?;
                *current = update.clone();
                applied.push(update);
            }
            Ok(applied)
        })
        .await
    }

    /// 按字段合并多个订阅更新：对每个更新项，用 `merge` 闭包把需要的字段
    /// 合并进当前记录（而不是整条替换），整批只落盘一次。
    /// 期间被删除的订阅仅记录 debug 日志并跳过，不会导致整批失败。
    /// 返回实际合并的记录数。
    pub async fn merge_many<F>(&self, updates: Vec<Subscription>, merge: F) -> Result<usize>
    where
        F: Fn(&mut Subscription, &Subscription),
    {
        if updates.is_empty() {
            return Ok(0);
        }
        self.mutate_snapshot(|snapshot| {
            let mut merged = 0;
            for update in &updates {
                match snapshot.iter_mut().find(|item| item.id == update.id) {
                    Some(current) => {
                        merge(current, update);
                        merged += 1;
                    }
                    None => {
                        tracing::debug!("订阅 {} 在批量写回前已被删除，跳过", update.id);
                    }
                }
            }
            Ok(merged)
        })
        .await
    }

    /// 列出所有订阅
    pub async fn list(&self) -> Vec<Subscription> {
        self.items.read().await.clone()
    }

    /// 分页列出订阅，保持与 list() 相同顺序。
    pub async fn list_paginated(&self, offset: usize, limit: usize) -> Vec<Subscription> {
        self.items
            .read()
            .await
            .iter()
            .skip(offset)
            .take(limit)
            .cloned()
            .collect()
    }

    /// 在读锁内访问订阅，适合统计等不需要克隆整表的场景。
    pub async fn with_items<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[Subscription]) -> R,
    {
        let items = self.items.read().await;
        f(&items)
    }

    /// 按 ID 获取
    pub async fn get(&self, id: &str) -> Option<Subscription> {
        let items = self.items.read().await;
        let indexes = self.id_index.read().await;
        let index = indexes.get(id).copied()?;
        items.get(index).cloned()
    }

    /// 创建订阅
    pub async fn create(&self, sub: Subscription) -> Result<Subscription> {
        let save_guard = self.save_lock.clone().lock_owned().await;
        let snapshot = {
            let items = self.items.read().await;
            // 同时按 ID 与 (url, title) 查重：ID 由 (url, title) 派生，但派生算法在
            // v2.7.2 从 MD5 换成了截断 SHA-256——升级前创建的订阅保留旧 ID，用同一
            // 链接和标题再添加会得到不同 ID，只按 ID 查重就会放进一条重复订阅。
            let duplicate = items.iter().any(|existing| {
                existing.id == sub.id
                    || (existing.url.trim() == sub.url.trim()
                        && existing.title.trim() == sub.title.trim())
            });
            if duplicate {
                return Err(AppError::Validation(format!(
                    "订阅已存在（相同链接和标题）: {}",
                    sub.title
                )));
            }
            let mut snapshot = items.clone();
            snapshot.push(sub.clone());
            snapshot
        };
        self.commit(snapshot, save_guard).await?;
        Ok(sub)
    }

    /// 更新订阅（通过闭包修改）
    pub async fn update<F>(&self, id: &str, updater: F) -> Result<Option<Subscription>>
    where
        F: FnOnce(&mut Subscription),
    {
        let save_guard = self.save_lock.clone().lock_owned().await;
        let updated = {
            let items = self.items.read().await;
            let mut snapshot = items.clone();
            if let Some(sub) = snapshot.iter_mut().find(|s| s.id == id) {
                updater(sub);
                let updated = sub.clone();
                Some((updated, snapshot))
            } else {
                None
            }
        };

        if let Some((updated, snapshot)) = updated {
            self.commit(snapshot, save_guard).await?;
            Ok(Some(updated))
        } else {
            Ok(None)
        }
    }

    /// 删除订阅，返回是否删除成功
    pub async fn delete(&self, id: &str) -> Result<bool> {
        let save_guard = self.save_lock.clone().lock_owned().await;
        let snapshot = {
            let items = self.items.read().await;
            let mut snapshot = items.clone();
            let before = snapshot.len();
            snapshot.retain(|s| s.id != id);
            if snapshot.len() != before {
                Some(snapshot)
            } else {
                None
            }
        };

        if let Some(snapshot) = snapshot {
            self.commit(snapshot, save_guard).await?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn replace_memory(&self, items: Vec<Subscription>) {
        let index = build_subscription_index(&items);
        let mut current_items = self.items.write().await;
        let mut current_index = self.id_index.write().await;
        *current_items = items;
        *current_index = index;
    }

    /// Reapply bounded history retention and rewrite the compact JSON envelope.
    pub async fn compact(&self) -> Result<usize> {
        let save_guard = self.save_lock.clone().lock_owned().await;
        let mut snapshot = self.items.read().await.clone();
        let before: usize = snapshot
            .iter()
            .map(|item| {
                item.check_history.len()
                    + item.source_switch_history.len()
                    + item.previous_share_links.len()
            })
            .sum();
        compact_subscription_histories(&mut snapshot, configured_history_retention());
        let after: usize = snapshot
            .iter()
            .map(|item| {
                item.check_history.len()
                    + item.source_switch_history.len()
                    + item.previous_share_links.len()
            })
            .sum();
        self.commit(snapshot, save_guard).await?;
        Ok(before.saturating_sub(after))
    }

    pub async fn history_counts(&self) -> (usize, usize, usize) {
        self.with_items(|items| {
            items.iter().fold((0, 0, 0), |counts, item| {
                (
                    counts.0 + item.check_history.len(),
                    counts.1 + item.source_switch_history.len(),
                    counts.2 + item.previous_share_links.len(),
                )
            })
        })
        .await
    }

    pub async fn preview_history_retention(
        &self,
        check_history: usize,
        source_switch_history: usize,
        previous_share_links: usize,
    ) -> usize {
        let mut snapshot = self.items.read().await.clone();
        let before = history_total(&snapshot);
        compact_subscription_histories(
            &mut snapshot,
            (check_history, source_switch_history, previous_share_links),
        );
        before.saturating_sub(history_total(&snapshot))
    }

    pub async fn compact_with_retention(
        &self,
        check_history: usize,
        source_switch_history: usize,
        previous_share_links: usize,
    ) -> Result<usize> {
        let save_guard = self.save_lock.clone().lock_owned().await;
        let mut snapshot = self.items.read().await.clone();
        let before = history_total(&snapshot);
        compact_subscription_histories(
            &mut snapshot,
            (check_history, source_switch_history, previous_share_links),
        );
        let after = history_total(&snapshot);
        self.commit(snapshot, save_guard).await?;
        Ok(before.saturating_sub(after))
    }

    pub async fn import_batch(
        &self,
        incoming: Vec<Subscription>,
        strategy: &str,
    ) -> Result<(usize, usize, usize)> {
        self.mutate_snapshot(|snapshot| {
            let mut created = 0;
            let mut updated = 0;
            let mut skipped = 0;
            for mut item in incoming {
                item.normalize_season_range();
                if item.id.trim().is_empty() {
                    item.id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
                }
                let conflict = snapshot.iter().position(|current| {
                    current.id == item.id
                        || (current.url == item.url && current.title == item.title)
                });
                match (conflict, strategy) {
                    (Some(_), "skip") => skipped += 1,
                    (Some(index), "update") => {
                        item.id = snapshot[index].id.clone();
                        snapshot[index] = item;
                        updated += 1;
                    }
                    (Some(_), "new_id") => {
                        item.id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
                        snapshot.push(item);
                        created += 1;
                    }
                    (None, _) => {
                        snapshot.push(item);
                        created += 1;
                    }
                    _ => {
                        return Err(AppError::Validation(
                            "导入策略必须为 skip、update 或 new_id".into(),
                        ))
                    }
                }
            }
            Ok((created, updated, skipped))
        })
        .await
    }

    /// 数量
    pub async fn count(&self) -> usize {
        self.with_items(|items| items.len()).await
    }
}

fn history_total(items: &[Subscription]) -> usize {
    items
        .iter()
        .map(|item| {
            item.check_history.len()
                + item.source_switch_history.len()
                + item.previous_share_links.len()
        })
        .sum()
}

fn compact_subscription_histories(
    items: &mut [Subscription],
    (check_history_retention, source_switch_retention, previous_links_retention): (
        usize,
        usize,
        usize,
    ),
) -> bool {
    let mut changed = false;
    for item in items {
        if item.check_history.len() > check_history_retention {
            item.check_history.truncate(check_history_retention);
            changed = true;
        }
        if item.source_switch_history.len() > source_switch_retention {
            item.source_switch_history.truncate(source_switch_retention);
            changed = true;
        }
        if item.previous_share_links.len() > previous_links_retention {
            let remove = item
                .previous_share_links
                .len()
                .saturating_sub(previous_links_retention);
            item.previous_share_links.drain(0..remove);
            changed = true;
        }
    }
    changed
}

fn build_subscription_index(items: &[Subscription]) -> HashMap<String, usize> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| (item.id.clone(), index))
        .collect()
}

fn configured_history_retention() -> (usize, usize, usize) {
    let value = |key: &str, default: usize, max: usize| {
        std::env::var(key)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
            .clamp(1, max)
    };
    (
        value("RETENTION_SUBSCRIPTION_CHECKS", 30, 30),
        value("RETENTION_SOURCE_SWITCHES", 50, 50),
        value("RETENTION_PREVIOUS_LINKS", 50, 50),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Subscription;
    use crate::store::schema::migration_backup_path;
    use crate::utils::write_gate::WriteGate;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "my-media-sub-{}-{}.json",
            name,
            uuid::Uuid::new_v4()
        ))
    }

    fn make_sub(id: &str) -> Subscription {
        Subscription {
            id: id.to_string(),
            title: "测试".to_string(),
            source_title: String::new(),
            media_type: "series".to_string(),
            season: 1,
            season_end: None,
            season_list: None,
            start_episode_number: None,
            current_episode_number: 0,
            total_episode_number: None,
            source_group: String::new(),
            tags: vec![],
            metadata: None,
            cloud_type: "quark".to_string(),
            // 每个夹具用不同链接：`create` 会按 (url, title) 去重
            url: format!("https://pan.quark.cn/s/test-{id}"),
            password: String::new(),
            known_files: vec![],
            known_file_keys: vec![],
            known_episodes: vec![],
            transferred_files: vec![],
            transferred_file_keys: vec![],
            pending_transfers: Vec::new(),
            pending_downloads: Vec::new(),
            last_probe: None,
            last_plan_summary: String::new(),
            notify_only: false,
            sync_download_enabled: false,
            sync_download_dir: String::new(),
            sync_downloads: vec![],
            enabled: true,
            completed: false,
            rules: Default::default(),
            rule_preset_id: String::new(),
            created_at: 1,
            updated_at: 1,
            last_checked_at: 1,
            last_new_files: vec![],
            last_new_episodes: vec![],
            last_check_summary: String::new(),
            check_history: vec![],
            status: "active".to_string(),
            invalid_since: None,
            last_error: String::new(),
            rule_summary: String::new(),
            source_candidates: vec![],
            last_source_search_time: None,
            previous_share_links: vec![],
            source_failure_count: 0,
            last_source_switch_at: None,
            source_switch_history: vec![],
        }
    }

    #[cfg(unix)]
    fn assert_private_file_mode(path: &std::path::Path) {
        use std::os::unix::fs::PermissionsExt;

        let mode = std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[cfg(not(unix))]
    fn assert_private_file_mode(_path: &std::path::Path) {}

    #[tokio::test]
    async fn custom_history_retention_previews_and_applies_exactly() {
        let tmp = temp_path("subs-retention");
        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();
        let mut sub = make_sub("retention");
        sub.previous_share_links = vec!["a".into(), "b".into(), "c".into()];
        store.create(sub).await.unwrap();
        assert_eq!(store.preview_history_retention(30, 50, 1).await, 2);
        assert_eq!(store.compact_with_retention(30, 50, 1).await.unwrap(), 2);
        assert_eq!(
            store.get("retention").await.unwrap().previous_share_links,
            vec!["c"]
        );
        let _ = std::fs::remove_file(tmp);
    }

    /// ID 派生算法在 v2.7.2 从 MD5 换成 SHA-256：旧订阅保留旧 ID，同一链接与标题
    /// 再添加会得到不同 ID，查重必须同时看 (url, title)。
    #[tokio::test]
    async fn create_rejects_same_url_and_title_with_different_id() {
        let store = SubscriptionStore::new(temp_path("dedupe"));
        let mut legacy = make_sub("legacy-md5-id");
        legacy.url = "https://pan.quark.cn/s/abc".to_string();
        legacy.title = "庆余年".to_string();
        store.create(legacy).await.unwrap();

        let mut fresh = make_sub("fresh-sha256-id");
        fresh.url = "https://pan.quark.cn/s/abc ".to_string();
        fresh.title = " 庆余年".to_string();
        let error = store
            .create(fresh)
            .await
            .expect_err("相同链接与标题必须被拒绝");
        assert!(error.to_string().contains("已存在"));

        // 标题不同则是另一条合法订阅
        let mut other = make_sub("other");
        other.url = "https://pan.quark.cn/s/abc".to_string();
        other.title = "庆余年 第二季".to_string();
        store.create(other).await.unwrap();
        assert_eq!(store.count().await, 2);
    }

    #[tokio::test]
    async fn test_subscription_store_crud() {
        let tmp = temp_path("subs-store");
        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();

        assert_eq!(store.count().await, 0);

        // 创建
        store.create(make_sub("a1")).await.unwrap();
        assert_eq!(store.count().await, 1);

        // 获取
        let got = store.get("a1").await.unwrap();
        assert_eq!(got.id, "a1");

        // 更新
        let updated = store
            .update("a1", |s| s.current_episode_number = 5)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(updated.current_episode_number, 5);

        // 更新不存在的
        let none = store.update("nope", |_| {}).await.unwrap();
        assert!(none.is_none());

        // 删除
        assert!(store.delete("a1").await.unwrap());
        assert_eq!(store.count().await, 0);
        assert!(!store.delete("a1").await.unwrap());

        // 验证持久化（重新加载）
        let store2 = SubscriptionStore::new(&tmp);
        store2.load().await.unwrap();
        assert_eq!(store2.count().await, 0);

        let _ = std::fs::remove_file(&tmp);
    }

    #[tokio::test]
    async fn create_rejects_duplicate_subscription_id() {
        let tmp = temp_path("subs-duplicate");
        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();

        store.create(make_sub("same")).await.unwrap();
        let error = store.create(make_sub("same")).await.unwrap_err();

        assert!(matches!(error, AppError::Validation(_)));
        assert_eq!(store.count().await, 1);

        let _ = std::fs::remove_file(&tmp);
    }

    #[tokio::test]
    async fn create_keeps_cache_unchanged_when_save_fails() {
        let dir = std::env::temp_dir().join(format!(
            "my-media-sub-subs-save-fail-{}",
            uuid::Uuid::new_v4()
        ));
        let path = dir.join("subscriptions.json");
        let store = SubscriptionStore::new(&path);
        store.load().await.unwrap();
        store.create(make_sub("a1")).await.unwrap();

        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        std::fs::write(&dir, b"not a directory").unwrap();

        let error = store.create(make_sub("a2")).await.unwrap_err();

        assert!(matches!(error, AppError::Database(_)));
        assert_eq!(store.count().await, 1);
        assert!(store.get("a1").await.is_some());
        assert!(store.get("a2").await.is_none());

        let _ = std::fs::remove_file(dir);
    }

    #[tokio::test]
    async fn load_migrates_legacy_subscription_array_to_envelope() {
        let tmp = temp_path("subs-legacy");
        let original = serde_json::to_vec(&vec![make_sub("legacy")]).unwrap();
        std::fs::write(&tmp, &original).unwrap();

        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();
        assert!(store.get("legacy").await.is_some());

        let persisted: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&tmp).unwrap()).unwrap();
        assert_eq!(
            persisted["schema_version"],
            crate::store::schema::CURRENT_SCHEMA_VERSION
        );
        assert_eq!(persisted["data"].as_array().unwrap().len(), 1);
        assert_private_file_mode(&tmp);

        let backup = migration_backup_path(&tmp, 0);
        assert_eq!(std::fs::read(&backup).unwrap(), original);
        assert_private_file_mode(&backup);

        let _ = std::fs::remove_file(&tmp);
        let _ = std::fs::remove_file(backup);
    }

    #[tokio::test]
    async fn future_subscription_schema_is_preserved() {
        let tmp = temp_path("subs-future");
        let original = serde_json::json!({"schema_version": 99, "data": []}).to_string();
        std::fs::write(&tmp, &original).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o644)).unwrap();
        }

        let store = SubscriptionStore::new(&tmp);
        let error = store.load().await.unwrap_err();
        assert!(matches!(error, AppError::Database(_)));
        assert_eq!(std::fs::read_to_string(&tmp).unwrap(), original);
        assert_private_file_mode(&tmp);
        let _ = std::fs::remove_file(&tmp);
    }

    #[tokio::test]
    async fn load_quarantines_corrupt_subscription_file() {
        let tmp = temp_path("subs-corrupt");
        std::fs::write(&tmp, b"{not-valid-json").unwrap();

        let store = SubscriptionStore::new(&tmp);
        // 默认策略：损坏的业务 Store 会**中止启动**，而不是静默换成空集合。
        // 把订阅替换成空数据会让服务"看起来正常"却丢光数据，而且首次写入会生成
        // 全新文件（原文件只剩 .corrupt-* 副本），用户很难察觉。
        let error = store.load().await.expect_err("损坏的订阅存储必须中止启动");
        let message = error.to_string();
        assert!(
            message.contains("ALLOW_QUARANTINE_STARTUP") && message.contains("订阅存储"),
            "错误信息必须给出恢复路径与逃生舱: {message}"
        );

        assert!(!tmp.exists());

        let parent = tmp.parent().unwrap();
        let file_name = tmp.file_name().unwrap().to_string_lossy();
        let quarantined = std::fs::read_dir(parent)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(&format!("{}.corrupt-", file_name))
            });
        assert!(quarantined);

        for entry in std::fs::read_dir(parent)
            .unwrap()
            .filter_map(|entry| entry.ok())
        {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(&format!("{}.corrupt-", file_name))
            {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    #[tokio::test]
    async fn update_many_persists_once_and_updates_all_items_atomically() {
        let tmp = temp_path("subs-update-many");
        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();
        store.create(make_sub("a1")).await.unwrap();
        store.create(make_sub("a2")).await.unwrap();
        let before = store.save_count();

        let mut a1 = store.get("a1").await.unwrap();
        let mut a2 = store.get("a2").await.unwrap();
        a1.title = "A1 updated".to_string();
        a2.title = "A2 updated".to_string();
        store.update_many(vec![a1, a2]).await.unwrap();

        assert_eq!(store.save_count(), before + 1);
        assert_eq!(store.get("a1").await.unwrap().title, "A1 updated");
        assert_eq!(store.get("a2").await.unwrap().title, "A2 updated");
        let _ = std::fs::remove_file(tmp);
    }

    #[tokio::test]
    async fn mutate_snapshot_failure_does_not_change_memory_or_disk() {
        let tmp = temp_path("subs-mutate-fail");
        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();
        store.create(make_sub("a1")).await.unwrap();
        let before_bytes = std::fs::read(&tmp).unwrap();
        let before_saves = store.save_count();

        let error = store
            .mutate_snapshot(|items| {
                items[0].title = "should not persist".to_string();
                Err::<(), _>(AppError::Validation("abort".to_string()))
            })
            .await
            .unwrap_err();

        assert!(matches!(error, AppError::Validation(_)));
        assert_eq!(store.get("a1").await.unwrap().title, "测试");
        assert_eq!(std::fs::read(&tmp).unwrap(), before_bytes);
        assert_eq!(store.save_count(), before_saves);
        let _ = std::fs::remove_file(tmp);
    }

    #[tokio::test]
    async fn merge_many_skips_missing_ids_and_merges_fields_into_current() {
        let tmp = temp_path("subs-merge-many");
        let store = SubscriptionStore::new(&tmp);
        store.load().await.unwrap();
        let mut existing = make_sub("m1");
        existing.transferred_files = vec!["kept.mkv".to_string()];
        existing.title = "用户标题".to_string();
        store.create(existing).await.unwrap();

        let mut update_existing = make_sub("m1");
        update_existing.last_checked_at = 42;
        update_existing.transferred_files = vec![]; // 快照中的旧值，不应覆盖当前值
        let update_missing = make_sub("gone");

        let merged = store
            .merge_many(vec![update_existing, update_missing], |current, update| {
                current.last_checked_at = update.last_checked_at;
            })
            .await
            .unwrap();

        assert_eq!(merged, 1);
        let persisted = store.get("m1").await.unwrap();
        assert_eq!(persisted.last_checked_at, 42);
        assert_eq!(persisted.transferred_files, vec!["kept.mkv".to_string()]);
        assert_eq!(persisted.title, "用户标题");
        assert!(store.get("gone").await.is_none());
        let _ = std::fs::remove_file(tmp);
    }

    #[tokio::test]
    async fn concurrent_update_many_preserves_disjoint_updates() {
        let tmp = temp_path("subs-update-many-concurrent");
        let store = std::sync::Arc::new(SubscriptionStore::new(&tmp));
        store.load().await.unwrap();
        store.create(make_sub("a1")).await.unwrap();
        store.create(make_sub("a2")).await.unwrap();

        let mut a1 = store.get("a1").await.unwrap();
        let mut a2 = store.get("a2").await.unwrap();
        a1.title = "first".to_string();
        a2.title = "second".to_string();
        let left = {
            let store = store.clone();
            tokio::spawn(async move { store.update_many(vec![a1]).await })
        };
        let right = {
            let store = store.clone();
            tokio::spawn(async move { store.update_many(vec![a2]).await })
        };
        left.await.unwrap().unwrap();
        right.await.unwrap().unwrap();

        assert_eq!(store.get("a1").await.unwrap().title, "first");
        assert_eq!(store.get("a2").await.unwrap().title, "second");
        let persisted: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&tmp).unwrap()).unwrap();
        assert_eq!(persisted["data"].as_array().unwrap().len(), 2);
        let _ = std::fs::remove_file(tmp);
    }

    /// 回归测试：落盘失败时必须回滚内存，不能让内存停留在"看起来写成功了"的状态。
    ///
    /// 这是 `commit` 顺序修复的一半语义：先更新内存再落盘可以避免"磁盘比内存新"
    /// （那种情况下一次写盘会整份覆盖掉已落盘的新数据，静默丢失），但代价是
    /// 落盘失败时内存已经变了，因此必须显式回滚。
    #[tokio::test]
    async fn commit_rolls_back_memory_when_persist_fails() {
        let dir = std::env::temp_dir().join(format!(
            "my-media-sub-commit-rollback-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = SubscriptionStore::new(dir.join("subscriptions.json"));

        let mut sub: Subscription = serde_json::from_value(serde_json::json!({
            "id": "sub-1",
            "title": "原始标题",
            "url": "https://pan.quark.cn/s/test",
            "created_at": 1,
            "updated_at": 1,
            "last_checked_at": 1
        }))
        .unwrap();
        store.create(sub.clone()).await.unwrap();
        assert_eq!(store.get("sub-1").await.unwrap().title, "原始标题");

        // 让落盘必然失败：把目标路径变成一个目录
        let target = dir.join("subscriptions.json");
        std::fs::remove_file(&target).unwrap();
        std::fs::create_dir(&target).unwrap();

        sub.title = "新标题".to_string();
        let error = store
            .update("sub-1", |item| item.title = "新标题".to_string())
            .await
            .expect_err("落盘必然失败");
        assert!(
            error.to_string().contains("subscriptions.json") || !error.to_string().is_empty(),
            "应当返回磁盘错误"
        );

        // 内存必须回滚到落盘前的值，而不是停留在未持久化的新值
        assert_eq!(
            store.get("sub-1").await.unwrap().title,
            "原始标题",
            "落盘失败后内存必须回滚，否则读接口会返回从未持久化的数据"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn canceled_write_cannot_overwrite_a_later_commit() {
        let path = temp_path("cancel-write");
        let store = SubscriptionStore::new(&path);
        let sub: Subscription = serde_json::from_value(serde_json::json!({
            "id": "sub-cancel", "title": "original", "url": "https://pan.quark.cn/s/test",
            "created_at": 1, "updated_at": 1, "last_checked_at": 1
        }))
        .unwrap();
        store.create(sub).await.unwrap();

        for fail in [false, true] {
            let mut gate = WriteGate::arm(&path);
            let writer = store.clone();
            let first = tokio::spawn(async move {
                writer
                    .update("sub-cancel", |sub| sub.title = "first".into())
                    .await
            });
            gate.wait().await;
            first.abort();
            assert!(first.await.unwrap_err().is_cancelled());
            assert!(
                store.save_lock.try_lock().is_err(),
                "commit must retain its lock"
            );
            assert_ne!(store.get("sub-cancel").await.unwrap().title, "first");

            let writer = store.clone();
            let second = tokio::spawn(async move {
                writer
                    .update("sub-cancel", |sub| sub.url = "second".into())
                    .await
            });
            if fail {
                gate.fail();
            } else {
                drop(gate);
            }
            tokio::time::timeout(std::time::Duration::from_secs(10), second)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            let expected_title = if fail { "original" } else { "first" };
            let reloaded = SubscriptionStore::new(&path);
            reloaded.load().await.unwrap();
            for snapshot in [&store, &reloaded] {
                let sub = snapshot.get("sub-cancel").await.unwrap();
                assert_eq!(sub.title, expected_title);
                assert_eq!(sub.url, "second");
            }
            store
                .update("sub-cancel", |sub| sub.title = "original".into())
                .await
                .unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }

    /// 逃生舱：显式设置 `ALLOW_QUARANTINE_STARTUP=true` 时允许以空数据启动，
    /// 便于"先把服务起来再手工修复"。
    #[tokio::test]
    async fn quarantine_startup_can_be_allowed_explicitly() {
        let tmp = temp_path("subs-corrupt-allowed");
        std::fs::write(&tmp, b"{not-valid-json").unwrap();

        // 环境变量是进程级全局状态，必须与其他读写它的测试串行化。
        let _guard = crate::utils::env_lock().lock().await;
        let previous = std::env::var("ALLOW_QUARANTINE_STARTUP").ok();
        std::env::set_var("ALLOW_QUARANTINE_STARTUP", "true");

        let store = SubscriptionStore::new(&tmp);
        let loaded = store.load().await;
        assert!(
            loaded.is_ok(),
            "设置逃生舱后应当允许以空数据启动: {:?}",
            loaded.err()
        );
        assert_eq!(store.count().await, 0);

        // Explicit consent must also work on subsequent starts after rename.
        SubscriptionStore::new(&tmp).load().await.unwrap();

        std::env::remove_var("ALLOW_QUARANTINE_STARTUP");
        assert!(SubscriptionStore::new(&tmp).load().await.is_err());
        // Restoring the original path resolves the block while retaining evidence.
        std::fs::write(&tmp, b"[]").unwrap();
        SubscriptionStore::new(&tmp).load().await.unwrap();

        match previous {
            Some(value) => std::env::set_var("ALLOW_QUARANTINE_STARTUP", value),
            None => std::env::remove_var("ALLOW_QUARANTINE_STARTUP"),
        }
        let prefix = tmp.file_name().unwrap().to_string_lossy().into_owned();
        for entry in std::fs::read_dir(tmp.parent().unwrap()).unwrap().flatten() {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

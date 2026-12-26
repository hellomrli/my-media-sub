use super::*;

/// 发送夸克网盘文件到 Aria2
pub(super) async fn send_to_aria2(
    State(state): State<Arc<DriveState>>,
    Json(req): Json<Aria2DownloadRequest>,
) -> Result<Json<Response<Aria2DownloadResponse>>> {
    let mut fids = req.fids;
    if !req.fid.trim().is_empty() {
        fids.push(req.fid);
    }
    fids = normalize_fids(fids);
    const MAX_SEND_FIDS: usize = 200;
    if fids.is_empty() {
        return Err(AppError::Validation("未选择要下载的文件".to_string()));
    }
    if fids.len() > MAX_SEND_FIDS {
        return Err(AppError::Validation(format!(
            "单次最多提交 {} 个文件到 Aria2",
            MAX_SEND_FIDS
        )));
    }

    let settings = state.settings_store.get().await;
    if settings.quark_cookie.trim().is_empty() {
        return Err(AppError::Validation("未配置夸克 Cookie".to_string()));
    }
    if settings.aria2_rpc_url.trim().is_empty() {
        return Err(AppError::Validation("未配置 Aria2 RPC URL".to_string()));
    }
    let quark = QuarkSaveClient::new(settings.quark_cookie);
    let aria2 = Aria2Client::new(settings.aria2_rpc_url, settings.aria2_secret, String::new());
    let batch_limit = settings.aria2_batch_submit_limit.max(1);
    let mut items = Vec::with_capacity(fids.len());

    for (batch_index, chunk) in fids.chunks(batch_limit).enumerate() {
        if batch_index > 0 {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        let download_infos = quark.download_infos(chunk).await?;
        for info in download_infos {
            let gid = aria2
                .add_uri(&info.download_url, Some(&info.file_name), &info.headers)
                .await?;
            items.push(Aria2DownloadItem {
                fid: info.fid,
                file_name: info.file_name,
                size: info.size,
                gid,
            });
        }
    }

    Ok(json_ok(Aria2DownloadResponse {
        success: true,
        count: items.len(),
        message: format!("已提交 {} 个 Aria2 下载任务", items.len()),
        items,
    }))
}

/// 获取 Aria2 下载任务状态
pub(super) async fn list_aria2_tasks(
    State(state): State<Arc<DriveState>>,
    Query(req): Query<Aria2TasksRequest>,
) -> Result<Json<Response<Aria2TasksResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let tasks = aria2
        .list_tasks(req.stopped_limit.min(MAX_STOPPED_LIMIT))
        .await?;

    let (subscriptions, notifications) = tokio::join!(
        state.subscription_store.list(),
        state.notification_store.list(true),
    );
    let contexts = aria2_automation_contexts(&notifications, &subscriptions);

    Ok(json_ok(Aria2TasksResponse {
        success: true,
        active: enrich_aria2_tasks(tasks.active, &contexts),
        waiting: enrich_aria2_tasks(tasks.waiting, &contexts),
        stopped: enrich_aria2_tasks(tasks.stopped, &contexts),
    }))
}

/// 查询单个 Aria2 任务；页面仅在任务离开活动队列时调用一次。
pub(super) async fn get_aria2_task(
    State(state): State<Arc<DriveState>>,
    AxumPath(gid): AxumPath<String>,
) -> Result<Json<Response<Aria2TaskView>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let task = aria2.task_status(&gid).await?;

    let (subscriptions, notifications) = tokio::join!(
        state.subscription_store.list(),
        state.notification_store.list(true),
    );
    let contexts = aria2_automation_contexts(&notifications, &subscriptions);
    let automation = contexts.get(&task.gid).cloned();
    Ok(json_ok(Aria2TaskView { task, automation }))
}

pub(super) fn enrich_aria2_tasks(
    tasks: Vec<Aria2Task>,
    contexts: &HashMap<String, Aria2AutomationContext>,
) -> Vec<Aria2TaskView> {
    tasks
        .into_iter()
        .map(|task| Aria2TaskView {
            automation: contexts.get(&task.gid).cloned(),
            task,
        })
        .collect()
}

pub(super) fn aria2_client(settings: &Settings) -> Result<Aria2Client> {
    if settings.aria2_rpc_url.trim().is_empty() {
        return Err(AppError::Validation("未配置 Aria2 RPC URL".to_string()));
    }

    Ok(Aria2Client::new(
        settings.aria2_rpc_url.clone(),
        settings.aria2_secret.clone(),
        String::new(),
    ))
}

pub(super) async fn pause_aria2_task(
    State(state): State<Arc<DriveState>>,
    AxumPath(gid): AxumPath<String>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let gid = aria2.pause(&gid).await?;
    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: "已暂停下载任务".to_string(),
        gid: Some(gid),
        affected_count: 1,
    }))
}

pub(super) async fn resume_aria2_task(
    State(state): State<Arc<DriveState>>,
    AxumPath(gid): AxumPath<String>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let gid = aria2.unpause(&gid).await?;
    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: "已继续下载任务".to_string(),
        gid: Some(gid),
        affected_count: 1,
    }))
}

pub(super) async fn stop_aria2_task(
    State(state): State<Arc<DriveState>>,
    AxumPath(gid): AxumPath<String>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let gid = aria2.force_remove(&gid).await?;
    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: "已停止下载任务".to_string(),
        gid: Some(gid),
        affected_count: 1,
    }))
}

/// Retry a failed/removed Aria2 task by submitting its original source again.
pub(super) async fn retry_aria2_task(
    State(state): State<Arc<DriveState>>,
    AxumPath(gid): AxumPath<String>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let new_gid = aria2.retry(&gid).await?;

    // 订阅自动下载的业务关联原本指向旧 GID。迁移记录后，新的任务仍会
    // 在活动中心显示为订阅任务；普通手动任务没有匹配记录则直接跳过。
    let old_gid = gid.trim().to_string();
    let now = crate::utils::unix_now();
    let candidates = state
        .subscription_store
        .list()
        .await
        .into_iter()
        .filter(|subscription| {
            subscription
                .sync_downloads
                .iter()
                .any(|download| download.gid == old_gid)
        })
        .collect::<Vec<_>>();
    if !candidates.is_empty() {
        if let Err(error) = state
            .subscription_store
            .merge_many(candidates, |subscription, _| {
                remap_subscription_download_gid(subscription, &old_gid, &new_gid, now);
            })
            .await
        {
            tracing::warn!(old_gid = %old_gid, new_gid = %new_gid, error = %error, "重试 Aria2 任务后更新订阅关联失败");
        }
    }

    // 成功创建新任务后移除旧的失败记录，避免下一次刷新同时展示两个
    // 相同文件；移除失败不影响已经提交的新任务。
    if new_gid != old_gid {
        let _ = aria2.remove_download_result(&old_gid).await;
    }
    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: "已重新加入 Aria2 下载队列".to_string(),
        gid: Some(new_gid),
        affected_count: 1,
    }))
}

pub(super) async fn delete_aria2_task(
    State(state): State<Arc<DriveState>>,
    AxumPath(gid): AxumPath<String>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let gid = gid.trim().to_string();
    if gid.is_empty() {
        return Err(AppError::Validation("Aria2 任务 GID 为空".to_string()));
    }

    if aria2.remove_download_result(&gid).await.is_err() {
        aria2.force_remove(&gid).await?;
        let _ = aria2.remove_download_result(&gid).await;
    }

    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: "已删除下载任务记录".to_string(),
        gid: Some(gid),
        affected_count: 1,
    }))
}

pub(super) async fn pause_all_aria2_tasks(
    State(state): State<Arc<DriveState>>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    aria2.pause_all().await?;
    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: "已暂停全部下载任务".to_string(),
        gid: None,
        affected_count: 0,
    }))
}

pub(super) async fn stop_all_aria2_tasks(
    State(state): State<Arc<DriveState>>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let tasks = aria2.list_tasks(1).await?;
    let gids: Vec<String> = tasks
        .active
        .into_iter()
        .chain(tasks.waiting)
        .map(|task| task.gid)
        .filter(|gid| !gid.trim().is_empty())
        .collect();

    let mut affected_count = 0usize;
    for gid in gids {
        aria2.force_remove(&gid).await?;
        affected_count += 1;
    }

    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: format!("已停止 {} 个下载任务", affected_count),
        gid: None,
        affected_count,
    }))
}

/// 清空 Aria2 中已停止（完成 / 出错 / 已移除）的任务记录。
pub(super) async fn purge_aria2_tasks(
    State(state): State<Arc<DriveState>>,
) -> Result<Json<Response<Aria2TaskActionResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    // 清空前先让下载监视器落盘尚未处理的完成状态，避免刚完成的任务
    // 在 15 秒后台轮询到达前被清掉，导致完成通知和订阅记录永久丢失。
    let stopped = aria2.list_stopped_tasks(MAX_STOPPED_LIMIT).await?;
    state
        .download_monitor
        .notify_completed_downloads(&stopped)
        .await;
    let affected_count = stopped.len();
    aria2.purge_download_result().await?;
    Ok(json_ok(Aria2TaskActionResponse {
        success: true,
        message: format!("已清空 {} 条已停止的下载记录", affected_count),
        gid: None,
        affected_count,
    }))
}

/// 测试 Aria2 RPC 连接
pub(super) async fn test_aria2(
    State(state): State<Arc<DriveState>>,
) -> Result<Json<Response<Aria2TestResponse>>> {
    let aria2 = aria2_client(&state.settings_store.get().await)?;
    let Aria2Version {
        version,
        enabled_features,
    } = aria2.get_version().await?;

    Ok(json_ok(Aria2TestResponse {
        success: true,
        message: format!("Aria2 连接成功，版本 {}", version),
        version,
        enabled_features,
    }))
}

/// 浏览指定媒体类型 Aria2 下载目录下的文件夹。
pub(super) async fn browse_aria2_dir(
    State(state): State<Arc<DriveState>>,
    Query(req): Query<Aria2BrowseRequest>,
) -> Result<Json<Response<Aria2BrowseResponse>>> {
    let settings = state.settings_store.get().await;
    let root = aria2_browse_root(&settings, req.media_type.trim());
    if root.is_empty() {
        return Err(AppError::Validation(
            "未配置当前媒体类型的 Aria2 下载目录".to_string(),
        ));
    }

    // 所有路径规范化、边界校验与目录枚举均在阻塞线程池中完成，避免 NFS/SMB 阻塞 tokio worker；
    // 对任何越界、不存在或非目录情况统一返回模糊错误，消除宿主机路径存在性预言机。
    let requested_raw = req.path.trim().to_string();
    let (root, requested, items) = tokio::task::spawn_blocking(
        move || -> Result<(PathBuf, PathBuf, Vec<Aria2DirectoryItem>)> {
            let root = canonical_dir(&root)?;
            let requested = if requested_raw.is_empty() {
                root.clone()
            } else {
                let candidate = Path::new(&requested_raw);
                let resolved = candidate
                    .canonicalize()
                    .map_err(|_| AppError::Validation("路径无效或超出允许目录范围".to_string()))?;
                if !resolved.is_dir() || !resolved.starts_with(&root) {
                    return Err(AppError::Validation(
                        "路径无效或超出允许目录范围".to_string(),
                    ));
                }
                resolved
            };

            let mut items = Vec::new();
            for entry in std::fs::read_dir(&requested)
                .map_err(|e| AppError::Internal(format!("读取目录失败: {}", e)))?
            {
                let entry =
                    entry.map_err(|e| AppError::Internal(format!("读取目录项失败: {}", e)))?;
                // DirEntry::file_type() 不跟随符号链接；非符号链接子目录一定位于已校验的 requested 内，
                // 无需逐条执行 O(n) canonicalize() syscall。
                let file_type = entry
                    .file_type()
                    .map_err(|e| AppError::Internal(format!("读取目录项类型失败: {}", e)))?;
                if !file_type.is_dir() {
                    continue;
                }
                let path = entry.path();
                if !path.starts_with(&root) {
                    continue;
                }
                items.push(Aria2DirectoryItem {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    path: path.display().to_string(),
                });
            }
            items.sort_by(|left, right| left.name.cmp(&right.name));
            Ok((root, requested, items))
        },
    )
    .await
    .map_err(|e| AppError::Internal(format!("目录浏览任务失败: {}", e)))??;

    let parent = requested
        .parent()
        .filter(|parent| requested != root && parent.starts_with(&root))
        .map(|parent| parent.display().to_string());

    Ok(json_ok(Aria2BrowseResponse {
        success: true,
        root: root.display().to_string(),
        current: requested.display().to_string(),
        parent,
        items,
    }))
}

pub(super) fn aria2_browse_root(settings: &Settings, media_type: &str) -> String {
    match media_type {
        "movie" => settings.aria2_movie_dir.trim().to_string(),
        "series" => settings.aria2_series_dir.trim().to_string(),
        "anime" => settings.aria2_anime_dir.trim().to_string(),
        media_type if media_type.starts_with("custom_") => {
            let id = media_type.trim_start_matches("custom_");
            settings
                .custom_categories
                .iter()
                .find(|category| category.id == id)
                .map(|category| category.aria2_dir.trim().to_string())
                .unwrap_or_default()
        }
        _ => String::new(),
    }
}

pub(super) fn canonical_dir(path: impl AsRef<Path>) -> Result<PathBuf> {
    let path = path
        .as_ref()
        .canonicalize()
        .map_err(|e| AppError::Validation(format!("目录不存在或不可访问: {}", e)))?;
    if !path.is_dir() {
        return Err(AppError::Validation("路径不是目录".to_string()));
    }
    Ok(path)
}

pub(super) fn normalize_fids(fids: Vec<String>) -> Vec<String> {
    let mut fids: Vec<String> = fids
        .into_iter()
        .map(|fid| fid.trim().to_string())
        .filter(|fid| !fid.is_empty())
        .collect();
    fids.sort();
    fids.dedup();
    fids
}

pub(super) fn remap_subscription_download_gid(
    subscription: &mut Subscription,
    old_gid: &str,
    new_gid: &str,
    submitted_at: i64,
) -> usize {
    let mut remapped = 0;
    for download in &mut subscription.sync_downloads {
        if download.gid == old_gid {
            download.gid = new_gid.to_string();
            download.submitted_at = submitted_at;
            download.completed_at = None;
            remapped += 1;
        }
    }
    if remapped > 0 {
        subscription.updated_at = submitted_at;
    }
    remapped
}

pub(super) fn default_stopped_limit() -> u64 {
    MAX_STOPPED_LIMIT
}

//! 订阅换源 API：候选搜索、探测评分、预览、应用、历史与回滚。

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;

use super::response::ApiResponse as Response;
use crate::app::AppContext;
use crate::clients::quark::QuarkShareProbe;
use crate::error::{AppError, Result};
use crate::models::subscription::{SourceCandidate, SourceSwitchHistoryItem};
use crate::services::notification::add_notification;
use crate::services::subscription_source_switch::{
    SourceSwitchPreview, SourceSwitchRollbackResult, SubscriptionSourceSwitchService,
};

/// 候选搜索响应里逐个探测有效性的数量上限。搜索本身截断到 20 个候选，
/// 这里取同值做全量探测：用户要求换源列表只保留有效链接，只探前几个会
/// 让失效链接继续留在列表里。全部并发执行，总耗时仍受单请求超时约束。
const AUTO_PROBE_CANDIDATE_LIMIT: usize = 20;
const AUTO_PROBE_TIMEOUT: Duration = Duration::from_secs(12);

/// 获取订阅的换源候选列表
pub async fn get_source_candidates(
    State(ctx): State<Arc<AppContext>>,
    Path(subscription_id): Path<String>,
) -> Result<Json<Response<Vec<SourceCandidate>>>> {
    let sub = ctx
        .subscription_store
        .get(&subscription_id)
        .await
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    Ok(Json(Response::ok(sub.source_candidates)))
}

#[derive(Debug, Deserialize)]
pub struct CandidateRequest {
    candidate_id: String,
}

/// 探测候选并返回应用前差异、安全条件和自动应用判定。
pub async fn preview_source_switch(
    State(ctx): State<Arc<AppContext>>,
    Path(subscription_id): Path<String>,
    Json(req): Json<CandidateRequest>,
) -> Result<Json<Response<SourceSwitchPreview>>> {
    let settings = ctx.settings_store.get().await;
    let sub = ctx
        .subscription_store
        .get(&subscription_id)
        .await
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    let candidate = sub
        .source_candidates
        .iter()
        .find(|candidate| candidate.id == req.candidate_id)
        .cloned()
        .ok_or_else(|| AppError::NotFound("候选项不存在".to_string()))?;
    let service = source_switch_service(&settings.pansou_api_url, &settings.quark_cookie);
    let scored = service
        .probe_and_score_candidate(
            &candidate,
            &settings.quark_cookie,
            crate::utils::time::unix_now_millis(),
        )
        .await?;
    persist_scored_candidate(&ctx, &subscription_id, scored.clone()).await?;
    let latest = ctx
        .subscription_store
        .get(&subscription_id)
        .await
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    let preview = service.preview_candidate(&latest, scored, &settings, crate::utils::unix_now());
    Ok(Json(Response::ok(preview)))
}

#[derive(Debug, Deserialize)]
pub struct ApplySourceSwitchRequest {
    candidate_id: String,
    /// 手动强制应用：仍要求探测、画质与季度匹配，可越过进度等策略门槛。
    #[serde(default)]
    force: bool,
}

#[derive(Debug, Serialize)]
pub struct ApplySourceSwitchResponse {
    success: bool,
    message: String,
    preview: SourceSwitchPreview,
    #[serde(skip_serializing_if = "Option::is_none")]
    check_summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    check_error: Option<String>,
}

/// 手动应用换源。API 会重新探测并强制季度、进度覆盖和历史失败安全条件。
pub async fn apply_source_switch(
    State(ctx): State<Arc<AppContext>>,
    Path(subscription_id): Path<String>,
    Json(req): Json<ApplySourceSwitchRequest>,
) -> Result<Json<Response<ApplySourceSwitchResponse>>> {
    let settings = ctx.settings_store.get().await;
    let sub = ctx
        .subscription_store
        .get(&subscription_id)
        .await
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    let candidate = sub
        .source_candidates
        .iter()
        .find(|candidate| candidate.id == req.candidate_id)
        .cloned()
        .ok_or_else(|| AppError::NotFound("候选项不存在".to_string()))?;
    let service = source_switch_service(&settings.pansou_api_url, &settings.quark_cookie);
    let scored = service
        .probe_and_score_candidate(
            &candidate,
            &settings.quark_cookie,
            crate::utils::time::unix_now_millis(),
        )
        .await?;
    let preview =
        service.preview_candidate(&sub, scored.clone(), &settings, crate::utils::unix_now());
    if !preview.probe_ok {
        return Err(AppError::Validation(format!(
            "候选探测失败，无法换源：{}",
            preview.warnings.join("；")
        )));
    }
    if !preview.quality_matches {
        return Err(AppError::Validation(
            "候选不含已选画质，请重新选择来源或调整订阅画质".to_string(),
        ));
    }
    if !preview.season_matches {
        return Err(AppError::Validation(
            "候选季度与订阅不匹配，禁止换源（含强制）".to_string(),
        ));
    }
    if preview.candidate.url.trim() == sub.url.trim()
        && preview.candidate.password.trim() == sub.password.trim()
    {
        return Err(AppError::Validation(
            "候选与当前分享链接相同，无需换源".to_string(),
        ));
    }
    // 强制仅可越过进度/分数/冷却等策略，不可越过探测、画质与季度匹配。
    if !req.force && !preview.can_apply {
        return Err(AppError::Validation(format!(
            "候选未通过安全检查：{}。若仍要换源，请确认风险后强制应用。",
            preview.warnings.join("；")
        )));
    }

    let reason = if req.force && !preview.can_apply {
        format!("用户强制应用（存在风险：{}）", preview.warnings.join("；"))
    } else {
        "用户确认预览后手动应用".to_string()
    };
    // 在 update 闭包内基于最新记录应用换源，仅修改换源流程拥有的字段，
    // 避免用旧快照整条覆盖并发写入（如转存 job 刚落盘的进度）。
    let mut apply_error: Option<AppError> = None;
    let sub = ctx
        .subscription_store
        .update(&subscription_id, |current| {
            match current
                .source_candidates
                .iter_mut()
                .find(|candidate| candidate.id == scored.id)
            {
                Some(candidate) => *candidate = scored.clone(),
                // 候选列表可能已被并发刷新，补回以便应用能找到
                None => current.source_candidates.push(scored.clone()),
            }
            match service.apply_source_switch_with_audit(current, &req.candidate_id, false, &reason)
            {
                Ok(()) => current.updated_at = crate::utils::unix_now(),
                Err(error) => apply_error = Some(error),
            }
        })
        .await?
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    if let Some(error) = apply_error {
        return Err(error);
    }

    let mut meta = HashMap::new();
    meta.insert("subscription_id".to_string(), Value::String(sub.id.clone()));
    meta.insert(
        "candidate_id".to_string(),
        Value::String(req.candidate_id.clone()),
    );
    meta.insert(
        "quality_score".to_string(),
        Value::from(preview.candidate.quality.score),
    );
    meta.insert("automatic".to_string(), Value::Bool(false));
    add_notification(
        &ctx.notification_store,
        "success",
        "subscription_source_switched",
        "换源成功".to_string(),
        format!("订阅「{}」已成功换源", sub.title),
        meta,
    )
    .await?;

    let (check_summary, check_error) = immediate_check(&ctx, &sub.id, &settings.quark_cookie).await;
    update_latest_history_check(&ctx, &sub.id, check_error.as_deref()).await?;
    Ok(Json(Response::ok(ApplySourceSwitchResponse {
        success: true,
        message: if check_error.is_none() {
            "换源成功，已立即检查订阅".to_string()
        } else {
            "换源成功，立即检查未完成".to_string()
        },
        preview,
        check_summary,
        check_error,
    })))
}

/// 手动触发换源搜索，并自动探测前5个高分候选的有效性
pub async fn trigger_source_search(
    State(ctx): State<Arc<AppContext>>,
    Path(subscription_id): Path<String>,
) -> Result<Json<Response<Vec<SourceCandidate>>>> {
    let settings = ctx.settings_store.get().await;
    let sub = ctx
        .subscription_store
        .get(&subscription_id)
        .await
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    let service = source_switch_service(&settings.pansou_api_url, &settings.quark_cookie);
    let mut candidates = service.search_source_candidates(&sub).await?;

    // 自动探测前几个候选的有效性。探测涉及外部分享请求，必须并发限时，
    // 避免单个慢源把整次搜索请求串行拖长。
    let now_ms = crate::utils::time::unix_now_millis();
    probe_top_candidates(
        &mut candidates,
        &settings.pansou_api_url,
        &settings.quark_cookie,
        now_ms,
    )
    .await;

    // 有效性筛选：移除夸克探测明确失败的候选（失效分享/取消分享），
    // 未探测成功的（超时/暂时错误）保留并由前端标注，避免误伤。
    let (candidates, removed) =
        SubscriptionSourceSwitchService::retain_valid_candidates(candidates);
    if removed > 0 {
        tracing::info!(
            "订阅 {} 换源候选过滤：移除 {} 个失效链接，保留 {} 个",
            sub.title,
            removed,
            candidates.len()
        );
    }

    let updated_candidates = candidates.clone();
    ctx.subscription_store
        .update(&sub.id, |subscription| {
            subscription.source_candidates = updated_candidates;
            subscription.last_source_search_time = Some(crate::utils::unix_now());
        })
        .await?;
    Ok(Json(Response::ok(candidates)))
}

async fn probe_top_candidates(
    candidates: &mut [SourceCandidate],
    pansou_url: &str,
    cookie: &str,
    now_ms: i64,
) {
    const MAX_CONCURRENT_CANDIDATE_PROBES: usize = 8;
    let probe_count = candidates.len().min(AUTO_PROBE_CANDIDATE_LIMIT);
    let semaphore = Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_CANDIDATE_PROBES));
    let mut tasks = JoinSet::new();
    for (index, candidate) in candidates.iter().take(probe_count).cloned().enumerate() {
        let pansou_url = pansou_url.to_string();
        let cookie = cookie.to_string();
        let semaphore = Arc::clone(&semaphore);
        tasks.spawn(async move {
            let _permit = semaphore
                .acquire_owned()
                .await
                .expect("换源候选探测并发信号量不会关闭");
            let redacted_url = crate::utils::redact_url(&candidate.url);
            let service = source_switch_service(&pansou_url, &cookie);
            let result = tokio::time::timeout(
                AUTO_PROBE_TIMEOUT,
                service.probe_and_score_candidate(&candidate, &cookie, now_ms),
            )
            .await;
            match result {
                Ok(Ok(scored)) => (index, redacted_url, Ok(scored)),
                Ok(Err(error)) => (index, redacted_url, Err(error.to_string())),
                Err(_) => (
                    index,
                    redacted_url,
                    Err(format!("超过 {} 秒未完成", AUTO_PROBE_TIMEOUT.as_secs())),
                ),
            }
        });
    }

    while let Some(result) = tasks.join_next().await {
        match result {
            Ok((index, _, Ok(scored))) => {
                if let Some(candidate) = candidates.get_mut(index) {
                    *candidate = scored;
                }
            }
            Ok((_, url, Err(error))) => {
                tracing::warn!("自动探测候选 {} 失败: {}", url, error);
            }
            Err(error) => {
                tracing::warn!("自动探测候选任务失败: {}", error);
            }
        }
    }
}

pub async fn get_source_switch_history(
    State(ctx): State<Arc<AppContext>>,
    Path(subscription_id): Path<String>,
) -> Result<Json<Response<Vec<SourceSwitchHistoryItem>>>> {
    let sub = ctx
        .subscription_store
        .get(&subscription_id)
        .await
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    Ok(Json(Response::ok(sub.source_switch_history)))
}

pub async fn rollback_source_switch(
    State(ctx): State<Arc<AppContext>>,
    Path(subscription_id): Path<String>,
) -> Result<Json<Response<SourceSwitchRollbackResult>>> {
    let settings = ctx.settings_store.get().await;
    let service = source_switch_service(&settings.pansou_api_url, &settings.quark_cookie);
    // 回滚在 update 闭包内基于最新记录执行，避免整条覆盖并发写入。
    let mut rollback_outcome: Option<Result<SourceSwitchRollbackResult>> = None;
    let sub = ctx
        .subscription_store
        .update(&subscription_id, |current| {
            let outcome = service.rollback_last_source(current);
            if outcome.is_ok() {
                current.updated_at = crate::utils::unix_now();
            }
            rollback_outcome = Some(outcome);
        })
        .await?
        .ok_or_else(|| AppError::NotFound("订阅不存在".to_string()))?;
    let result =
        rollback_outcome.ok_or_else(|| AppError::Validation("回滚未执行".to_string()))??;

    let mut meta = HashMap::new();
    meta.insert("subscription_id".to_string(), Value::String(sub.id.clone()));
    meta.insert(
        "restored_url".to_string(),
        Value::String(result.restored_url.clone()),
    );
    add_notification(
        &ctx.notification_store,
        "warning",
        "subscription_source_rolled_back",
        "来源已回滚".to_string(),
        format!("订阅「{}」已回滚到上一来源", sub.title),
        meta,
    )
    .await?;
    let _ = immediate_check(&ctx, &sub.id, &settings.quark_cookie).await;
    Ok(Json(Response::ok(result)))
}

pub fn routes(ctx: Arc<AppContext>) -> axum::Router {
    use axum::routing::{get, post};

    axum::Router::new()
        .route(
            "/api/subscriptions/{id}/source-candidates",
            get(get_source_candidates),
        )
        .route(
            "/api/subscriptions/{id}/source-candidates/preview",
            post(preview_source_switch),
        )
        .route(
            "/api/subscriptions/{id}/source-candidates/apply",
            post(apply_source_switch),
        )
        .route(
            "/api/subscriptions/{id}/source-candidates/search",
            post(trigger_source_search),
        )
        .route(
            "/api/subscriptions/{id}/source-history",
            get(get_source_switch_history),
        )
        .route(
            "/api/subscriptions/{id}/source-history/rollback",
            post(rollback_source_switch),
        )
        .with_state(ctx)
}

fn source_switch_service(pansou_url: &str, cookie: &str) -> SubscriptionSourceSwitchService {
    SubscriptionSourceSwitchService::with_pansou_api_url(
        Arc::new(QuarkShareProbe::new(cookie)),
        pansou_api_url_option(pansou_url),
    )
}

async fn persist_scored_candidate(
    ctx: &Arc<AppContext>,
    subscription_id: &str,
    scored: SourceCandidate,
) -> Result<()> {
    ctx.subscription_store
        .update(subscription_id, |subscription| {
            if let Some(candidate) = subscription
                .source_candidates
                .iter_mut()
                .find(|candidate| candidate.id == scored.id)
            {
                *candidate = scored;
            }
        })
        .await?;
    Ok(())
}

async fn immediate_check(
    ctx: &Arc<AppContext>,
    subscription_id: &str,
    cookie: &str,
) -> (Option<String>, Option<String>) {
    if cookie.trim().is_empty() {
        return (
            None,
            Some("未配置夸克 Cookie，已跳过换源后的立即检查".to_string()),
        );
    }
    match ctx
        .check_service
        .check_subscription_with_options(subscription_id, cookie, false)
        .await
    {
        Ok(result) => (Some(result.summary), None),
        Err(error) => (None, Some(error.to_string())),
    }
}

async fn update_latest_history_check(
    ctx: &Arc<AppContext>,
    subscription_id: &str,
    error: Option<&str>,
) -> Result<()> {
    ctx.subscription_store
        .update(subscription_id, |subscription| {
            if let Some(history) = subscription
                .source_switch_history
                .iter_mut()
                .find(|history| history.status == "succeeded")
            {
                history.error = error.unwrap_or_default().to_string();
            }
        })
        .await?;
    Ok(())
}

fn pansou_api_url_option(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

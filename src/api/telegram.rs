use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::{
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, State},
    http::{Extensions, HeaderMap, StatusCode},
    routing::{get, post},
    Router,
};

use crate::services::telegram_bot::{TelegramBotService, TelegramUpdate};

const WEBHOOK_RATE_WINDOW: Duration = Duration::from_secs(60);
const WEBHOOK_MAX_REQUESTS_PER_WINDOW: usize = 120;
const WEBHOOK_MAX_TRACKED_KEYS: usize = 4_096;

static WEBHOOK_RATE_LIMITER: LazyLock<Mutex<HashMap<String, VecDeque<Instant>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn webhook_rate_allowed(key: String, now: Instant) -> bool {
    let mut map = WEBHOOK_RATE_LIMITER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let cutoff = now.checked_sub(WEBHOOK_RATE_WINDOW).unwrap_or(now);
    map.retain(|_, hits| {
        while hits.front().is_some_and(|t| *t < cutoff) {
            hits.pop_front();
        }
        !hits.is_empty()
    });
    if map.len() >= WEBHOOK_MAX_TRACKED_KEYS && !map.contains_key(&key) {
        if let Some(oldest) = map
            .iter()
            .min_by_key(|(_, hits)| hits.front().copied().unwrap_or(now))
            .map(|(k, _)| k.clone())
        {
            map.remove(&oldest);
        }
    }
    let hits = map.entry(key).or_default();
    if hits.len() >= WEBHOOK_MAX_REQUESTS_PER_WINDOW {
        return false;
    }
    hits.push_back(now);
    true
}

#[derive(Default, serde::Deserialize)]
struct AuditQuery {
    limit: Option<usize>,
}

async fn audits(
    State(service): State<Arc<TelegramBotService>>,
    Query(query): Query<AuditQuery>,
) -> axum::Json<crate::api::response::ApiResponse<Vec<crate::store::TelegramCommandAudit>>> {
    axum::Json(crate::api::response::ApiResponse::ok(
        service.audits(query.limit.unwrap_or(100).min(500)).await,
    ))
}

async fn webhook(
    State(service): State<Arc<TelegramBotService>>,
    Path(path_secret): Path<String>,
    extensions: Extensions,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    let rate_key = extensions
        .get::<ConnectInfo<std::net::SocketAddr>>()
        .map(|info| info.0.ip().to_string())
        .unwrap_or_else(|| "direct-webhook".to_string());
    if !webhook_rate_allowed(rate_key, Instant::now()) {
        return StatusCode::TOO_MANY_REQUESTS;
    }

    // 先验证路径与 Header Secret，再反序列化 JSON：
    // 既避免未认证流量消耗 JSON 解析 CPU，也消除 400 vs 404 的状态码预言机。
    let header_secret = headers
        .get("x-telegram-bot-api-secret-token")
        .and_then(|value| value.to_str().ok());
    if !service.webhook_matches(&path_secret, header_secret).await {
        return StatusCode::NOT_FOUND;
    }

    let Ok(update) = serde_json::from_slice::<TelegramUpdate>(&body) else {
        return StatusCode::BAD_REQUEST;
    };

    tokio::spawn(async move {
        service.handle_update_bounded(update).await;
    });
    StatusCode::OK
}

/// Telegram update 的实际体积远小于此值（文本消息通常 < 10 KiB）。
/// 认证中间件对 webhook 前缀放行（它用随机路径 + Header secret 双重认证），
/// 因此这是唯一能在验密之前限制「未认证请求解析 JSON 体」成本的地方：
/// axum 默认体限制是 2 MiB，一个扫描器即可用它放大 CPU 与带宽。
const TELEGRAM_WEBHOOK_BODY_LIMIT: usize = 64 * 1024;

pub fn routes(service: Arc<TelegramBotService>) -> Router {
    Router::new()
        .route("/api/telegram/audits", get(audits))
        .route("/api/telegram/webhook/{path_secret}", post(webhook))
        .layer(DefaultBodyLimit::max(TELEGRAM_WEBHOOK_BODY_LIMIT))
        .with_state(service)
}

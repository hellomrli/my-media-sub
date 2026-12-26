use super::web_push::{
    encrypt_payload, vapid_authorization, MAX_ENCRYPTED_BYTES, PUSH_TTL_SECONDS,
};
use crate::clients::http_pool;
use crate::clients::http_pool::ObservedRequestBuilder;
use crate::error::{AppError, Result};
use crate::models::{Notification, Settings};
use crate::store::{NotificationStore, SettingsStore};
use crate::utils::metrics::global_metrics;
use regex::Regex;
use reqwest::Client;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::Duration;
use tokio::time::sleep;

fn hardcoded_regex(pattern: &str) -> Regex {
    Regex::new(pattern)
        .unwrap_or_else(|error| panic!("invalid hard-coded push regex `{pattern}`: {error}"))
}

/// 用于清理失效浏览器推送订阅的全局 SettingsStore 句柄。
/// PushService 通常只持有一份 Settings 快照，无法回写；推送派发入口
/// （notification 服务）在派发时注册该句柄，供 404/410 剪除使用。
static PRUNE_SETTINGS_STORE: OnceLock<Arc<SettingsStore>> = OnceLock::new();

/// HTML 模板中的用户内容转义，防止标题/正文里的 `<`、`>`、`&` 破坏模板或
/// 让 Telegram/PushPlus 等上游拒绝整条消息。
fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn register_settings_store_for_pruning(store: &Arc<SettingsStore>) {
    let _ = PRUNE_SETTINGS_STORE.set(store.clone());
}

/// 订阅端点已失效（RFC 8030 规定 404 / 410），应从存储中删除。
///
/// 旧实现依赖 `web-push` 把状态码映射成的 `short_description`
/// （`endpoint_not_found` / `endpoint_not_valid`）；自实现后直接看 HTTP 状态码，
/// 语义更直白也更少一层间接。
fn is_endpoint_gone_status(status: reqwest::StatusCode) -> bool {
    matches!(
        status,
        reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::GONE
    )
}

/// 推送级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl PushLevel {
    pub fn from_name(value: &str) -> Option<Self> {
        match value {
            "info" => Some(Self::Info),
            "success" => Some(Self::Success),
            "warning" => Some(Self::Warning),
            "error" => Some(Self::Error),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    fn emoji(&self) -> &str {
        match self {
            Self::Info => "ℹ️",
            Self::Success => "✅",
            Self::Warning => "⚠️",
            Self::Error => "❌",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Info => 0,
            Self::Success => 1,
            Self::Warning => 2,
            Self::Error => 3,
        }
    }
}

/// 业务推送事件
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushEvent {
    SubscriptionUpdated,
    SubscriptionFailed,
    SubscriptionCompleted,
    TransferSaved,
    DownloadCompleted,
    DownloadFailed,
    QuarkSignin,
    NotificationDigest,
    JobQueueBacklog,
}

impl PushEvent {
    pub fn from_name(value: &str) -> Option<Self> {
        match value {
            "subscription_updated" => Some(Self::SubscriptionUpdated),
            "subscription_failed" => Some(Self::SubscriptionFailed),
            "subscription_completed" => Some(Self::SubscriptionCompleted),
            "transfer_saved" => Some(Self::TransferSaved),
            "download_completed" => Some(Self::DownloadCompleted),
            "download_failed" => Some(Self::DownloadFailed),
            "quark_signin" => Some(Self::QuarkSignin),
            "notification_digest" => Some(Self::NotificationDigest),
            "job_queue_backlog" => Some(Self::JobQueueBacklog),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::SubscriptionUpdated => "subscription_updated",
            Self::SubscriptionFailed => "subscription_failed",
            Self::SubscriptionCompleted => "subscription_completed",
            Self::TransferSaved => "transfer_saved",
            Self::DownloadCompleted => "download_completed",
            Self::DownloadFailed => "download_failed",
            Self::QuarkSignin => "quark_signin",
            Self::NotificationDigest => "notification_digest",
            Self::JobQueueBacklog => "job_queue_backlog",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PushDeliveryReport {
    pub results: HashMap<String, bool>,
    pub errors: HashMap<String, String>,
    pub attempts: HashMap<String, usize>,
}

#[derive(Debug, Clone, Copy)]
pub struct PushRetryPolicy {
    pub max_attempts: usize,
    pub initial_delay: Duration,
    pub max_delay: Duration,
}

impl PushRetryPolicy {
    pub fn single_attempt() -> Self {
        Self {
            max_attempts: 1,
            initial_delay: Duration::ZERO,
            max_delay: Duration::ZERO,
        }
    }

    pub fn background_default() -> Self {
        Self {
            max_attempts: 3,
            initial_delay: Duration::from_secs(2),
            max_delay: Duration::from_secs(10),
        }
    }

    fn attempts(&self) -> usize {
        self.max_attempts.max(1)
    }

    fn delay_for_retry(&self, retry_index: u32) -> Duration {
        if self.initial_delay.is_zero() {
            return Duration::ZERO;
        }

        let multiplier = 2_u32.saturating_pow(retry_index);
        self.initial_delay
            .saturating_mul(multiplier)
            .min(self.max_delay)
    }
}

type ChannelSendFuture<'a> = Pin<Box<dyn Future<Output = Result<bool>> + Send + 'a>>;

trait PushChannel: Sync {
    fn id(&self) -> &'static str;
    fn is_enabled(&self, settings: &Settings) -> bool;
    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a>;
}

struct WecomChannel;
struct WxpusherChannel;
struct TelegramChannel;
struct BarkChannel;
struct GotifyChannel;
struct PushplusChannel;
struct ServerchanChannel;
struct BrowserChannel;
struct WebhookChannel;

impl PushChannel for WecomChannel {
    fn id(&self) -> &'static str {
        "wecom"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.wecom_bot_url.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_wecom(title, message, level))
    }
}

impl PushChannel for WxpusherChannel {
    fn id(&self) -> &'static str {
        "wxpusher"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.wxpusher_app_token.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        _level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_wxpusher(title, message))
    }
}

impl PushChannel for TelegramChannel {
    fn id(&self) -> &'static str {
        "telegram"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.telegram_bot_token.is_empty() && !settings.telegram_chat_id.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_telegram(title, message, level, service.settings.push_silent))
    }
}

impl PushChannel for BarkChannel {
    fn id(&self) -> &'static str {
        "bark"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.bark_url.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_bark(title, message, level))
    }
}

impl PushChannel for GotifyChannel {
    fn id(&self) -> &'static str {
        "gotify"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.gotify_url.is_empty() && !settings.gotify_token.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_gotify(title, message, level))
    }
}

impl PushChannel for PushplusChannel {
    fn id(&self) -> &'static str {
        "pushplus"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.pushplus_token.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        _level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_pushplus(title, message))
    }
}

impl PushChannel for ServerchanChannel {
    fn id(&self) -> &'static str {
        "serverchan"
    }

    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.serverchan_key.is_empty()
    }

    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        _level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_serverchan(title, message))
    }
}

impl PushChannel for BrowserChannel {
    fn id(&self) -> &'static str {
        "browser"
    }
    fn is_enabled(&self, settings: &Settings) -> bool {
        !settings.browser_push_subscriptions.is_empty()
    }
    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_browser_push(title, message, level))
    }
}

impl PushChannel for WebhookChannel {
    fn id(&self) -> &'static str {
        "webhook"
    }
    fn is_enabled(&self, settings: &Settings) -> bool {
        settings.webhook_enabled && !settings.webhook_urls.is_empty()
    }
    fn send<'a>(
        &'a self,
        service: &'a PushService,
        title: &'a str,
        message: &'a str,
        level: PushLevel,
    ) -> ChannelSendFuture<'a> {
        Box::pin(service.send_webhooks(title, message, level))
    }
}

fn push_channels() -> [&'static dyn PushChannel; 9] {
    static WECOM: WecomChannel = WecomChannel;
    static WXPUSHER: WxpusherChannel = WxpusherChannel;
    static TELEGRAM: TelegramChannel = TelegramChannel;
    static BARK: BarkChannel = BarkChannel;
    static GOTIFY: GotifyChannel = GotifyChannel;
    static PUSHPLUS: PushplusChannel = PushplusChannel;
    static SERVERCHAN: ServerchanChannel = ServerchanChannel;
    static BROWSER: BrowserChannel = BrowserChannel;
    static WEBHOOK: WebhookChannel = WebhookChannel;

    [
        &WECOM,
        &WXPUSHER,
        &TELEGRAM,
        &BARK,
        &GOTIFY,
        &PUSHPLUS,
        &SERVERCHAN,
        &BROWSER,
        &WEBHOOK,
    ]
}

fn push_channel_by_id(id: &str) -> Option<&'static dyn PushChannel> {
    push_channels()
        .into_iter()
        .find(|channel| channel.id() == id)
}

include!("push/channel_methods.rs");

/// 推送服务
pub struct PushService {
    settings: Settings,
    client: Client,
    telegram_reply_markup: Option<serde_json::Value>,
    telegram_image_url: Option<String>,
}

impl PushService {
    pub fn new(settings: Settings) -> Self {
        let client = http_pool::short_client();

        Self {
            settings,
            client,
            telegram_reply_markup: None,
            telegram_image_url: None,
        }
    }

    /// 携带 Telegram 消息缩略图（图片 URL）。仅在 URL 非空时生效，
    /// 其余渠道不受影响。
    pub fn with_telegram_image(mut self, image_url: Option<String>) -> Self {
        let is_http = image_url
            .as_deref()
            .map(str::trim)
            .is_some_and(|url| url.starts_with("http://") || url.starts_with("https://"));
        if !is_http {
            return self;
        }
        self.telegram_image_url = image_url;
        self
    }

    pub fn with_telegram_actions(
        mut self,
        event: PushEvent,
        notification_id: Option<&str>,
        subscription_id: Option<&str>,
        download_job_id: Option<&str>,
    ) -> Self {
        if self.settings.telegram_bot_mode == "disabled"
            || self.settings.telegram_bot_allowed_user_ids.len() != 1
            || self
                .settings
                .telegram_chat_id
                .trim()
                .parse::<i64>()
                .is_err()
        {
            return self;
        }
        let expires_at = crate::utils::unix_now() + 15 * 60;
        let mut buttons = Vec::new();
        if let Some(notification_id) = notification_id {
            if let Some(data) = crate::services::telegram_bot::telegram_prompt_callback_data(
                &self.settings,
                "view",
                notification_id,
                expires_at,
            ) {
                buttons.push(json!({"text": "查看详情", "callback_data": data}));
            }
            if let Some(data) = crate::services::telegram_bot::telegram_prompt_callback_data(
                &self.settings,
                "read",
                notification_id,
                expires_at,
            ) {
                buttons.push(json!({"text": "标记已读", "callback_data": data}));
            }
        }
        if matches!(
            event,
            PushEvent::SubscriptionUpdated
                | PushEvent::SubscriptionFailed
                | PushEvent::SubscriptionCompleted
        ) {
            if let Some(subscription_id) = subscription_id {
                if let Some(data) = crate::services::telegram_bot::telegram_prompt_callback_data(
                    &self.settings,
                    "check",
                    subscription_id,
                    expires_at,
                ) {
                    buttons.push(json!({"text": "重新检查", "callback_data": data}));
                }
            }
        }
        if event == PushEvent::TransferSaved {
            if let Some(job_id) = download_job_id {
                if let Some(data) = crate::services::telegram_bot::telegram_prompt_callback_data(
                    &self.settings,
                    "download",
                    job_id,
                    expires_at,
                ) {
                    buttons.push(json!({"text": "继续下载", "callback_data": data}));
                }
            }
        }
        if !buttons.is_empty() {
            self.telegram_reply_markup = Some(json!({"inline_keyboard": [buttons]}));
        }
        self
    }

    /// 获取已启用的推送渠道
    pub fn enabled_channels(&self) -> Vec<String> {
        push_channels()
            .into_iter()
            .filter(|channel| channel.is_enabled(&self.settings))
            .map(|channel| channel.id().to_string())
            .collect()
    }

    pub fn event_enabled(&self, event: PushEvent) -> bool {
        match event {
            PushEvent::SubscriptionUpdated => self.settings.push_on_update,
            PushEvent::SubscriptionFailed => self.settings.push_on_failed,
            PushEvent::SubscriptionCompleted => self.settings.push_on_completed,
            PushEvent::TransferSaved => self.settings.push_on_save,
            PushEvent::DownloadCompleted | PushEvent::DownloadFailed => {
                self.settings.push_on_download_completed
            }
            PushEvent::QuarkSignin => self.settings.push_on_quark_signin,
            PushEvent::NotificationDigest | PushEvent::JobQueueBacklog => true,
        }
    }

    pub fn channels_for_event(&self, event: PushEvent, level: PushLevel) -> Vec<String> {
        if !self.event_enabled(event) || level.rank() < self.minimum_level().rank() {
            return Vec::new();
        }
        if self.is_quiet_now()
            && !(level == PushLevel::Error && self.settings.push_quiet_allow_error)
        {
            return Vec::new();
        }
        let enabled = self.enabled_channels();
        self.settings
            .push_event_routes
            .get(event.as_str())
            .map(|routes| {
                routes
                    .iter()
                    .filter(|id| enabled.contains(id))
                    .cloned()
                    .collect()
            })
            .unwrap_or(enabled)
    }

    pub fn render_template(
        &self,
        event: PushEvent,
        title: &str,
        message: &str,
        level: PushLevel,
    ) -> (String, String) {
        let render = |template: &str| {
            template
                .replace("{{title}}", title)
                .replace("{{message}}", message)
                .replace("{{event}}", event.as_str())
                .replace("{{level}}", level.as_str())
        };
        (
            render(&self.settings.push_title_template),
            render(&self.settings.push_message_template),
        )
    }

    fn minimum_level(&self) -> PushLevel {
        PushLevel::from_name(&self.settings.push_min_level).unwrap_or(PushLevel::Info)
    }

    fn is_quiet_now(&self) -> bool {
        if !self.settings.push_quiet_hours_enabled {
            return false;
        }
        // 使用宿主时区（容器内可通过 TZ 环境变量设置），而非硬编码 UTC+8。
        let hour = jiff::ZonedDateTime::now().hour() as u8;
        quiet_hour(
            hour,
            self.settings.push_quiet_start_hour,
            self.settings.push_quiet_end_hour,
        )
    }

    /// 发送推送到所有启用的渠道
    pub async fn send_detailed(
        &self,
        title: &str,
        message: &str,
        level: PushLevel,
    ) -> PushDeliveryReport {
        let channels = self.enabled_channels();
        self.send_to_channels_detailed(&channels, title, message, level)
            .await
    }

    /// 发送推送到指定渠道
    pub async fn send_to_channels_detailed(
        &self,
        channels: &[String],
        title: &str,
        message: &str,
        level: PushLevel,
    ) -> PushDeliveryReport {
        self.send_to_channels_with_retry_detailed(
            channels,
            title,
            message,
            level,
            PushRetryPolicy::single_attempt(),
        )
        .await
    }

    pub async fn send_to_channels_with_retry_detailed(
        &self,
        channels: &[String],
        title: &str,
        message: &str,
        level: PushLevel,
        retry_policy: PushRetryPolicy,
    ) -> PushDeliveryReport {
        let mut report = PushDeliveryReport::default();
        for channel in channels {
            let Some(channel_impl) = push_channel_by_id(channel)
                .filter(|channel_impl| channel_impl.is_enabled(&self.settings))
            else {
                report.results.insert(channel.clone(), false);
                report
                    .errors
                    .insert(channel.clone(), "渠道未配置或未启用".to_string());
                report.attempts.insert(channel.clone(), 0);
                continue;
            };

            let channel_retry = if channel == "webhook" {
                PushRetryPolicy::single_attempt()
            } else {
                retry_policy
            };
            let (success, attempts, last_error) = send_with_retry(channel_retry, || {
                channel_impl.send(self, title, message, level)
            })
            .await;

            report.results.insert(channel.clone(), success);
            report.attempts.insert(channel.clone(), attempts);
            if !success {
                let error = if attempts > 1 {
                    format!("尝试 {} 次后失败: {}", attempts, last_error)
                } else {
                    last_error
                };
                report.errors.insert(channel.clone(), error);
            }
        }

        report
    }

    /// 按全局场景开关发送业务事件推送。
    #[allow(dead_code)]
    pub async fn send_event(
        &self,
        event: PushEvent,
        title: &str,
        message: &str,
        level: PushLevel,
    ) -> HashMap<String, bool> {
        self.send_event_detailed(event, title, message, level)
            .await
            .results
    }

    pub async fn send_event_detailed(
        &self,
        event: PushEvent,
        title: &str,
        message: &str,
        level: PushLevel,
    ) -> PushDeliveryReport {
        self.send_event_with_retry_detailed(
            event,
            title,
            message,
            level,
            PushRetryPolicy::single_attempt(),
        )
        .await
    }

    pub async fn send_event_with_retry_detailed(
        &self,
        event: PushEvent,
        title: &str,
        message: &str,
        level: PushLevel,
        retry_policy: PushRetryPolicy,
    ) -> PushDeliveryReport {
        if !self.event_enabled(event) {
            return PushDeliveryReport::default();
        }

        let channels = self.channels_for_event(event, level);
        let (title, message) = self.render_template(event, title, message, level);
        self.send_to_channels_with_retry_detailed(&channels, &title, &message, level, retry_policy)
            .await
    }

    async fn send_browser_push(
        &self,
        title: &str,
        message: &str,
        level: PushLevel,
    ) -> Result<bool> {
        let payload = serde_json::to_vec(
            &json!({"title": title, "body": message, "level": level.as_str(), "url": "/?tab=notifications"}),
        )?;

        let mut succeeded = 0usize;
        let mut gone_endpoints: Vec<String> = Vec::new();
        for subscription in &self.settings.browser_push_subscriptions {
            // 单个订阅出错只记录并跳过，不能中断其余订阅者的推送。
            let encrypted =
                match encrypt_payload(&subscription.p256dh, &subscription.auth, &payload) {
                    Ok(encrypted) => encrypted,
                    Err(error) => {
                        tracing::warn!(
                            "Browser Push 载荷加密失败，跳过订阅 {}: {error}",
                            sanitize_push_error(&subscription.endpoint)
                        );
                        continue;
                    }
                };
            if encrypted.len() > MAX_ENCRYPTED_BYTES {
                tracing::warn!(
                    "Browser Push 载荷过大（{} 字节 > {} 字节上限），跳过订阅 {}",
                    encrypted.len(),
                    MAX_ENCRYPTED_BYTES,
                    sanitize_push_error(&subscription.endpoint)
                );
                continue;
            }
            let authorization = match vapid_authorization(
                &self.settings.browser_push_vapid_private_key,
                &self.settings.browser_push_vapid_public_key,
                &subscription.endpoint,
                &self.settings.browser_push_subject,
            ) {
                Ok(value) => value,
                Err(error) => {
                    tracing::warn!(
                        "Browser Push VAPID 签名失败，跳过订阅 {}: {error}",
                        sanitize_push_error(&subscription.endpoint)
                    );
                    continue;
                }
            };

            // 发送前复检 DNS 并钉死已校验的公网地址，同时禁止重定向，防御 DNS Rebinding 与 302 内网 SSRF。
            let (pinned_host, pinned_addr) =
                match http_pool::resolve_public_https_endpoint(&subscription.endpoint).await {
                    Ok(resolved) => resolved,
                    Err(reason) => {
                        tracing::warn!(
                            "Browser Push 端点安全校验未通过，跳过发送: {} ({})",
                            sanitize_push_error(&subscription.endpoint),
                            reason
                        );
                        continue;
                    }
                };
            let push_client = match http_pool::build_pinned_no_redirect_client(
                &pinned_host,
                pinned_addr,
                std::time::Duration::from_secs(20),
            ) {
                Ok(client) => client,
                Err(error) => {
                    tracing::warn!("构造 Browser Push 客户端失败: {error}");
                    continue;
                }
            };

            let response = push_client
                .post(&subscription.endpoint)
                .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
                .header(reqwest::header::CONTENT_ENCODING, "aes128gcm")
                .header(reqwest::header::AUTHORIZATION, authorization)
                .header("ttl", PUSH_TTL_SECONDS.to_string())
                .body(encrypted)
                .send_observed("browser_push")
                .await;

            match response {
                Ok(response) if response.status().is_success() => succeeded += 1,
                Ok(response) if is_endpoint_gone_status(response.status()) => {
                    tracing::info!(
                        "Browser Push 订阅已失效（{}），将从设置中移除: {}",
                        response.status(),
                        sanitize_push_error(&subscription.endpoint)
                    );
                    gone_endpoints.push(subscription.endpoint.clone());
                }
                Ok(mut response) => {
                    // 流式读取最多 4 KiB 便于排查，避免上游返回超大页面造成内存放大。
                    let status = response.status();
                    let mut raw = Vec::new();
                    while raw.len() < 4096 {
                        match response.chunk().await {
                            Ok(Some(chunk)) => {
                                let remaining = 4096 - raw.len();
                                raw.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
                            }
                            _ => break,
                        }
                    }
                    let body: String = String::from_utf8_lossy(&raw).chars().take(512).collect();
                    tracing::warn!(
                        "Browser Push 发送失败（{}）: {}",
                        status,
                        sanitize_push_error(&body)
                    );
                }
                Err(error) => {
                    tracing::warn!(
                        "Browser Push 发送失败: {}",
                        sanitize_push_error(&error.to_string())
                    );
                }
            }
        }

        // 404/410 说明订阅已被推送服务回收，从设置里剪掉，避免后续每轮都白跑。
        if !gone_endpoints.is_empty() {
            if let Some(store) = PRUNE_SETTINGS_STORE.get() {
                if let Err(error) = store
                    .update(|settings| {
                        settings
                            .browser_push_subscriptions
                            .retain(|item| !gone_endpoints.contains(&item.endpoint));
                    })
                    .await
                {
                    tracing::warn!("清理失效 Browser Push 订阅失败: {error}");
                }
            }
        }

        Ok(succeeded > 0)
    }

    async fn send_webhooks(&self, title: &str, message: &str, level: PushLevel) -> Result<bool> {
        let payload = versioned_webhook_payload(title, message, level);
        let bytes = serde_json::to_vec(&payload)?;
        let signature = if self.settings.webhook_secret.is_empty() {
            String::new()
        } else {
            let key = ring::hmac::Key::new(
                ring::hmac::HMAC_SHA256,
                self.settings.webhook_secret.as_bytes(),
            );
            ring::hmac::sign(&key, &bytes)
                .as_ref()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        };
        let previous_signature = if self.settings.webhook_previous_secret.is_empty()
            || self.settings.webhook_previous_secret_expires_at < crate::utils::unix_now()
        {
            String::new()
        } else {
            ring::hmac::sign(
                &ring::hmac::Key::new(
                    ring::hmac::HMAC_SHA256,
                    self.settings.webhook_previous_secret.as_bytes(),
                ),
                &bytes,
            )
            .as_ref()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
        };
        let mut success = 0usize;
        for url in self.settings.webhook_urls.iter().take(5) {
            let url = url.clone();
            let bytes = bytes.clone();
            let signature = signature.clone();
            let previous_signature = previous_signature.clone();
            let client = self.client.clone();
            let (delivered, _, _) =
                send_with_retry(PushRetryPolicy::background_default(), move || {
                    let mut request = client
                        .post(&url)
                        .header("content-type", "application/json")
                        .header("x-media-sub-webhook-version", "1.0")
                        .body(bytes.clone());
                    if !signature.is_empty() {
                        request = request
                            .header("x-media-sub-signature-256", format!("sha256={signature}"));
                    }
                    if !previous_signature.is_empty() {
                        request = request.header(
                            "x-media-sub-signature-256-previous",
                            format!("sha256={previous_signature}"),
                        );
                    }
                    async move {
                        request
                            .send_observed("push")
                            .await
                            .map(|response| response.status().is_success())
                            .map_err(AppError::from)
                    }
                })
                .await;
            if delivered {
                success += 1;
            }
        }
        Ok(success == self.settings.webhook_urls.iter().take(5).count())
    }

    push_channel_methods!();
}

/// 从通知 meta 中读取可用于 Telegram 缩略图的海报地址。
pub async fn notification_thumbnail(
    store: &NotificationStore,
    notification_id: Option<&str>,
) -> Option<String> {
    let notification_id = notification_id?;
    let notifications = store.list(true).await;
    let notification = notifications
        .into_iter()
        .find(|item| item.id == notification_id)?;
    notification
        .meta
        .get("poster_url")
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"))
        .map(ToString::to_string)
}

fn versioned_webhook_payload(title: &str, message: &str, level: PushLevel) -> serde_json::Value {
    let context = crate::observability::current_context();
    json!({
        "version": "1.0", "event_id": uuid::Uuid::new_v4().to_string(),
        "event": "notification", "occurred_at": crate::utils::unix_now(),
        "correlation_id": context.correlation_id, "subscription_id": context.subscription_id,
        "job_id": context.job_id,
        "data": {"title": title, "message": message, "level": level.as_str()}
    })
}

fn quiet_hour(hour: u8, start: u8, end: u8) -> bool {
    if start == end {
        return true;
    }
    if start < end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    }
}

async fn send_with_retry<F, Fut>(
    retry_policy: PushRetryPolicy,
    mut send_attempt: F,
) -> (bool, usize, String)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<bool>>,
{
    let max_attempts = retry_policy.attempts();
    let mut attempts = 0;
    let mut last_error = "渠道返回失败状态".to_string();

    for attempt_index in 0..max_attempts {
        attempts += 1;
        match send_attempt().await {
            Ok(true) => return (true, attempts, last_error),
            Ok(false) => {
                last_error = "渠道返回失败状态".to_string();
            }
            Err(e) => {
                last_error = sanitize_push_error(&e.to_string());
            }
        }

        if attempt_index + 1 < max_attempts {
            let delay = retry_policy.delay_for_retry(attempt_index as u32);
            if !delay.is_zero() {
                sleep(delay).await;
            }
        }
    }

    (false, attempts, last_error)
}

fn sanitize_push_error(value: &str) -> String {
    static TOKEN_RE: LazyLock<Regex> =
        LazyLock::new(|| hardcoded_regex(r"(?i)(token|key|sendkey|access_token)=([^&\s]+)"));
    static BOT_RE: LazyLock<Regex> =
        LazyLock::new(|| hardcoded_regex(r"(?i)bot[0-9]+:[A-Za-z0-9_-]+"));
    static SERVERCHAN_RE: LazyLock<Regex> = LazyLock::new(|| hardcoded_regex(r"SCT[A-Za-z0-9]+"));

    let sanitized = TOKEN_RE.replace_all(value, "$1=***");
    let sanitized = BOT_RE.replace_all(&sanitized, "bot***");
    let sanitized = SERVERCHAN_RE.replace_all(&sanitized, "SCT***");
    let sanitized = sanitized.to_string();

    const MAX_ERROR_LEN: usize = 300;
    if sanitized.chars().count() > MAX_ERROR_LEN {
        format!(
            "{}...",
            sanitized.chars().take(MAX_ERROR_LEN).collect::<String>()
        )
    } else {
        sanitized
    }
}

#[allow(dead_code)]
pub async fn record_push_message(
    notification_store: &NotificationStore,
    source_event: &str,
    title: &str,
    message: &str,
    level: PushLevel,
    results: &HashMap<String, bool>,
) {
    record_push_message_with_errors(
        notification_store,
        source_event,
        title,
        message,
        level,
        results,
        &HashMap::new(),
    )
    .await;
}

pub async fn record_push_message_with_errors(
    notification_store: &NotificationStore,
    source_event: &str,
    title: &str,
    message: &str,
    level: PushLevel,
    results: &HashMap<String, bool>,
    errors: &HashMap<String, String>,
) {
    let report = PushDeliveryReport {
        results: results.clone(),
        errors: errors.clone(),
        attempts: HashMap::new(),
    };
    record_push_message_report(
        notification_store,
        source_event,
        title,
        message,
        level,
        &report,
    )
    .await;
}

pub async fn record_push_message_report(
    notification_store: &NotificationStore,
    source_event: &str,
    title: &str,
    message: &str,
    level: PushLevel,
    report: &PushDeliveryReport,
) {
    record_push_message_report_for_notification(
        notification_store,
        None,
        source_event,
        title,
        message,
        level,
        report,
    )
    .await;
}

pub async fn record_push_message_report_for_notification(
    notification_store: &NotificationStore,
    notification_id: Option<&str>,
    source_event: &str,
    title: &str,
    message: &str,
    level: PushLevel,
    report: &PushDeliveryReport,
) {
    let results = &report.results;

    if results.is_empty() {
        return;
    }

    let success_count = results.values().filter(|&&ok| ok).count();
    let failed_count = results.len().saturating_sub(success_count);
    global_metrics().add_push_results(success_count as u64, failed_count as u64);
    let record_level = if failed_count > 0 {
        "warning"
    } else {
        level.as_str()
    };

    let push_meta = push_report_meta(source_event, title, message, level, report);

    if let Some(notification_id) = notification_id {
        match notification_store
            .update(notification_id, |notification| {
                notification
                    .meta
                    .insert("push".to_string(), json!(push_meta.clone()));
                if notification.level != "error" && record_level == "warning" {
                    notification.level = "warning".to_string();
                    notification.read = false;
                }
            })
            .await
        {
            Ok(Some(_)) => return,
            Ok(None) => {
                tracing::warn!("待合并的通知不存在，改为写入独立通知: {}", notification_id);
            }
            Err(e) => {
                tracing::warn!("合并推送记录失败: {}", e);
                return;
            }
        }
    }

    let notification = Notification {
        id: uuid::Uuid::new_v4().to_string(),
        level: record_level.to_string(),
        event: source_event.to_string(),
        title: title.to_string(),
        message: message.to_string(),
        meta: HashMap::from([("push".to_string(), json!(push_meta))]),
        read: false,
        created_at: crate::utils::unix_now(),
    };

    if let Err(e) = notification_store.add(notification).await {
        tracing::warn!("保存推送记录失败: {}", e);
    }
}

fn push_report_meta(
    source_event: &str,
    title: &str,
    message: &str,
    level: PushLevel,
    report: &PushDeliveryReport,
) -> HashMap<String, serde_json::Value> {
    let results = &report.results;
    let success_count = results.values().filter(|&&ok| ok).count();
    let failed_count = results.len().saturating_sub(success_count);

    HashMap::from([
        ("source_event".to_string(), json!(source_event)),
        ("push_title".to_string(), json!(title)),
        ("push_message".to_string(), json!(message)),
        ("push_level".to_string(), json!(level.as_str())),
        ("results".to_string(), json!(results)),
        ("errors".to_string(), json!(report.errors)),
        ("attempts".to_string(), json!(report.attempts)),
        ("success_count".to_string(), json!(success_count)),
        ("failed_count".to_string(), json!(failed_count)),
        (
            "channels".to_string(),
            json!(results.keys().cloned().collect::<Vec<_>>()),
        ),
    ])
}

#[cfg(test)]
include!("push/tests.rs");

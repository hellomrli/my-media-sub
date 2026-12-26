use axum::http::HeaderMap;
use axum::{
    extract::{Path, State},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use std::sync::Arc;

use super::response::ApiResponse as Response;
use crate::error::{AppError, Result};
use crate::models::{
    settings::{
        normalize_aria2_batch_submit_limit, normalize_check_interval_minutes,
        normalize_external_api_max_concurrency, normalize_job_class_max_concurrency,
        normalize_job_max_concurrency, normalize_subscription_check_max_concurrency,
        DASHBOARD_WIDGET_IDS,
    },
    CustomCategory, RulePreset,
};
use crate::services::{QuarkSigninScheduler, SubscriptionScheduler};
use crate::store::{
    settings::{SECRET_KEYS, SUPPORTED_CLOUD_TYPES},
    SettingsStore,
};

/// 设置路由状态
pub struct SettingsState {
    pub store: Arc<SettingsStore>,
    pub scheduler: Arc<SubscriptionScheduler>,
    pub quark_signin_scheduler: Arc<QuarkSigninScheduler>,
}

#[derive(Serialize)]
struct SecretFieldResponse {
    key: String,
    value: String,
}

#[derive(Serialize)]
struct SettingFieldSchema {
    key: &'static str,
    label: &'static str,
    kind: &'static str,
    group: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    default: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<Vec<&'static str>>,
    secret: bool,
    editable: bool,
}

#[derive(Serialize)]
struct SettingsSchemaResponse {
    fields: Vec<SettingFieldSchema>,
    secret_keys: Vec<&'static str>,
    supported_cloud_types: Vec<&'static str>,
}

macro_rules! setting_field {
    ($key:literal, $label:literal, $kind:literal, $group:literal, $default:expr) => {
        SettingFieldSchema {
            key: $key,
            label: $label,
            kind: $kind,
            group: $group,
            default: Some(serde_json::json!($default)),
            options: None,
            secret: SECRET_KEYS.contains(&$key),
            editable: true,
        }
    };
    ($key:literal, $label:literal, $kind:literal, $group:literal, $default:expr, [$($option:literal),+]) => {
        SettingFieldSchema {
            key: $key,
            label: $label,
            kind: $kind,
            group: $group,
            default: Some(serde_json::json!($default)),
            options: Some(vec![$($option),+]),
            secret: SECRET_KEYS.contains(&$key),
            editable: true,
        }
    };
}

fn settings_schema() -> SettingsSchemaResponse {
    let fields = vec![
        setting_field!("app_username", "用户名", "text", "basic", "admin"),
        setting_field!("app_password", "密码", "password", "basic", "change-me"),
        setting_field!(
            "trust_proxy_headers",
            "信任反向代理转发头",
            "boolean",
            "advanced",
            false
        ),
        setting_field!(
            "allowed_hosts",
            "允许的 Host 白名单",
            "string_list",
            "advanced",
            serde_json::json!([])
        ),
        setting_field!(
            "hsts_enabled",
            "发送 HSTS 头（整个主机名都走 HTTPS 时才开启）",
            "boolean",
            "advanced",
            false
        ),
        setting_field!("aria2_rpc_url", "Aria2 RPC URL", "url", "basic", ""),
        setting_field!("aria2_secret", "Aria2 Secret", "password", "basic", ""),
        setting_field!("aria2_movie_dir", "Aria2 电影下载目录", "path", "basic", ""),
        setting_field!(
            "aria2_series_dir",
            "Aria2 连续剧下载目录",
            "path",
            "basic",
            ""
        ),
        setting_field!("aria2_anime_dir", "Aria2 动画下载目录", "path", "basic", ""),
        setting_field!(
            "media_metadata_files_enabled",
            "下载完成写入媒体库元数据文件",
            "boolean",
            "basic",
            false
        ),
        setting_field!(
            "metadata_provider",
            "元数据提供方",
            "select",
            "basic",
            "tmdb",
            ["tmdb", "douban", "none"]
        ),
        setting_field!("tmdb_api_key", "TMDB API Key", "password", "basic", ""),
        setting_field!("tmdb_language", "TMDB 语言", "text", "basic", "zh-CN"),
        setting_field!("quark_cookie", "夸克 Cookie", "password", "quark", ""),
        setting_field!(
            "quark_signin_cookie",
            "签到 Cookie",
            "password",
            "quark",
            ""
        ),
        setting_field!(
            "quark_save_enabled",
            "启用自动转存",
            "boolean",
            "quark",
            false
        ),
        setting_field!(
            "quark_signin_enabled",
            "启用每日自动签到",
            "boolean",
            "quark",
            false
        ),
        setting_field!("quark_signin_hour", "签到小时", "number", "quark", 8),
        setting_field!("quark_save_movie_dir", "电影目录", "path", "quark", "/电影"),
        setting_field!(
            "quark_save_series_dir",
            "连续剧目录",
            "path",
            "quark",
            "/连续剧"
        ),
        setting_field!("quark_save_anime_dir", "动画目录", "path", "quark", "/动画"),
        setting_field!(
            "dashboard_widgets",
            "首页卡片",
            "array",
            "basic",
            DASHBOARD_WIDGET_IDS[..2].to_vec()
        ),
        setting_field!(
            "custom_categories",
            "自定义分类",
            "custom_categories",
            "quark",
            Vec::<serde_json::Value>::new()
        ),
        setting_field!(
            "browser_push_vapid_private_key",
            "Browser Push 私钥",
            "password",
            "push",
            ""
        ),
        setting_field!(
            "browser_push_vapid_public_key",
            "Browser Push 公钥",
            "text",
            "push",
            ""
        ),
        setting_field!(
            "browser_push_subject",
            "VAPID 联系方式",
            "text",
            "push",
            "mailto:admin@localhost"
        ),
        setting_field!(
            "browser_push_subscriptions",
            "Browser Push 订阅",
            "array",
            "push",
            Vec::<serde_json::Value>::new()
        ),
        setting_field!("webhook_enabled", "启用 Webhook", "boolean", "push", false),
        setting_field!(
            "webhook_urls",
            "Webhook URLs",
            "array",
            "push",
            Vec::<String>::new()
        ),
        setting_field!("webhook_secret", "Webhook Secret", "password", "push", ""),
        setting_field!(
            "webhook_previous_secret",
            "Webhook Previous Secret",
            "password",
            "push",
            ""
        ),
        setting_field!(
            "push_event_routes",
            "事件渠道路由",
            "object",
            "push",
            serde_json::json!({})
        ),
        setting_field!(
            "push_min_level",
            "最低推送级别",
            "select",
            "push",
            "info",
            ["info", "success", "warning", "error"]
        ),
        setting_field!(
            "push_quiet_hours_enabled",
            "启用安静时段",
            "boolean",
            "push",
            false
        ),
        setting_field!(
            "push_quiet_start_hour",
            "安静时段开始",
            "number",
            "push",
            23
        ),
        setting_field!("push_quiet_end_hour", "安静时段结束", "number", "push", 8),
        setting_field!(
            "push_quiet_allow_error",
            "错误绕过安静时段",
            "boolean",
            "push",
            true
        ),
        setting_field!(
            "push_dedup_window_seconds",
            "重复限频秒数",
            "number",
            "push",
            300
        ),
        setting_field!(
            "push_digest_enabled",
            "启用聚合摘要",
            "boolean",
            "push",
            false
        ),
        setting_field!(
            "push_digest_window_minutes",
            "摘要聚合分钟",
            "number",
            "push",
            15
        ),
        setting_field!(
            "push_title_template",
            "推送标题模板",
            "text",
            "push",
            "{{title}}"
        ),
        setting_field!(
            "push_message_template",
            "推送正文模板",
            "text",
            "push",
            "{{message}}"
        ),
        setting_field!("push_on_update", "订阅更新推送", "boolean", "push", true),
        setting_field!("push_on_failed", "订阅失效推送", "boolean", "push", true),
        setting_field!("push_on_completed", "订阅完结推送", "boolean", "push", true),
        setting_field!("push_on_save", "转存完成推送", "boolean", "push", true),
        setting_field!(
            "push_on_download_completed",
            "下载完成推送",
            "boolean",
            "push",
            true
        ),
        setting_field!(
            "push_on_quark_signin",
            "夸克签到推送",
            "boolean",
            "push",
            true
        ),
        setting_field!("push_silent", "静默推送", "boolean", "push", false),
        setting_field!("wecom_bot_url", "企业微信 Webhook", "password", "push", ""),
        setting_field!(
            "telegram_bot_token",
            "Telegram Bot Token",
            "password",
            "push",
            ""
        ),
        setting_field!("telegram_chat_id", "Telegram Chat ID", "text", "push", ""),
        setting_field!(
            "telegram_bot_mode",
            "Telegram Bot 接入模式",
            "select",
            "push",
            "disabled",
            ["disabled", "long_polling", "webhook"]
        ),
        setting_field!(
            "telegram_bot_allowed_user_ids",
            "Telegram Bot 用户 ID 白名单",
            "array",
            "push",
            Vec::<i64>::new()
        ),
        setting_field!(
            "telegram_bot_allowed_chat_ids",
            "Telegram Bot Chat ID 白名单",
            "array",
            "push",
            Vec::<i64>::new()
        ),
        setting_field!(
            "telegram_bot_private_only",
            "Telegram Bot 仅允许私聊",
            "boolean",
            "push",
            true
        ),
        setting_field!(
            "telegram_bot_webhook_public_url",
            "Telegram Bot Webhook 公网地址",
            "url",
            "push",
            ""
        ),
        setting_field!(
            "telegram_bot_webhook_path_secret",
            "Telegram Bot Webhook 随机路径",
            "password",
            "push",
            ""
        ),
        setting_field!(
            "telegram_bot_webhook_secret",
            "Telegram Bot Webhook Header Secret",
            "password",
            "push",
            ""
        ),
        setting_field!(
            "wxpusher_app_token",
            "WxPusher App Token",
            "password",
            "push",
            ""
        ),
        setting_field!("wxpusher_uids", "WxPusher UIDs", "text", "push", ""),
        setting_field!("bark_url", "Bark URL", "password", "push", ""),
        setting_field!("serverchan_key", "Server酱 SendKey", "password", "push", ""),
        setting_field!("gotify_url", "Gotify URL", "url", "push", ""),
        setting_field!("gotify_token", "Gotify Token", "password", "push", ""),
        setting_field!("pushplus_token", "PushPlus Token", "password", "push", ""),
        setting_field!(
            "subscription_check_interval_minutes",
            "订阅检查间隔",
            "number",
            "automation",
            60
        ),
        setting_field!(
            "subscription_check_max_concurrency",
            "订阅检查最大并发",
            "number",
            "automation",
            4
        ),
        setting_field!(
            "external_api_max_concurrency",
            "外部 API 最大并发",
            "number",
            "automation",
            8
        ),
        setting_field!(
            "job_max_concurrency",
            "后台任务全局并发",
            "number",
            "automation",
            4
        ),
        setting_field!(
            "job_transfer_max_concurrency",
            "转存任务并发",
            "number",
            "automation",
            2
        ),
        setting_field!(
            "job_metadata_max_concurrency",
            "元数据任务并发",
            "number",
            "automation",
            2
        ),
        setting_field!(
            "job_push_max_concurrency",
            "推送任务并发",
            "number",
            "automation",
            4
        ),
        setting_field!(
            "job_maintenance_mode",
            "后台任务维护模式",
            "boolean",
            "automation",
            false
        ),
        setting_field!(
            "aria2_batch_submit_limit",
            "Aria2 单批提交大小",
            "number",
            "automation",
            20
        ),
        setting_field!(
            "subscription_scheduler_enabled",
            "启用自动检查",
            "boolean",
            "automation",
            false
        ),
        setting_field!(
            "auto_download_new_subscription_items",
            "自动下载新订阅项",
            "boolean",
            "automation",
            false
        ),
        setting_field!(
            "auto_source_switch_enabled",
            "允许自动应用换源",
            "boolean",
            "automation",
            false
        ),
        setting_field!(
            "auto_source_switch_mode",
            "自动换源模式",
            "select",
            "automation",
            "search_only",
            ["search_only", "apply"]
        ),
        setting_field!(
            "source_switch_min_score",
            "候选最低质量分",
            "number",
            "automation",
            70
        ),
        setting_field!(
            "source_switch_min_score_delta",
            "最低质量分差",
            "number",
            "automation",
            10
        ),
        setting_field!(
            "source_switch_failure_threshold",
            "连续失效阈值",
            "number",
            "automation",
            2
        ),
        setting_field!(
            "source_switch_cooldown_hours",
            "换源冷却小时",
            "number",
            "automation",
            24
        ),
        setting_field!(
            "default_rename_template",
            "默认重命名模板",
            "text",
            "automation",
            ""
        ),
        setting_field!(
            "pansou_api_url",
            "PanSou API URL",
            "password",
            "advanced",
            ""
        ),
        setting_field!(
            "cloud_types",
            "云盘类型",
            "multi_select",
            "advanced",
            ["quark"],
            ["quark"]
        ),
    ];

    SettingsSchemaResponse {
        fields,
        secret_keys: active_secret_keys(),
        supported_cloud_types: SUPPORTED_CLOUD_TYPES.to_vec(),
    }
}

fn active_secret_keys() -> Vec<&'static str> {
    SECRET_KEYS.to_vec()
}

async fn get_settings_schema() -> Json<Response<SettingsSchemaResponse>> {
    Json(Response::ok(settings_schema()))
}

/// 获取设置（公开视图，脱敏密钥）
async fn get_settings(
    State(state): State<Arc<SettingsState>>,
) -> Result<Json<Response<serde_json::Value>>> {
    let settings = state.store.get().await;
    Ok(Json(Response::ok(public_settings(settings)?)))
}

fn public_settings(settings: crate::models::Settings) -> Result<serde_json::Value> {
    let mut value = serde_json::to_value(settings)?;

    if let Some(obj) = value.as_object_mut() {
        for key in SECRET_KEYS {
            // browser_push_subscriptions 是结构化数组而非字符串密钥：
            // 掩码写回会把字段类型破坏成空串。只上报 configured 标志，
            // 原始数据整个移除，不进入公共视图。
            if *key == "browser_push_subscriptions" {
                let configured = obj
                    .get(*key)
                    .and_then(|v| v.as_array())
                    .map(|items| !items.is_empty())
                    .unwrap_or(false);
                obj.insert(
                    format!("{}_configured", key),
                    serde_json::Value::Bool(configured),
                );
                obj.remove(*key);
                continue;
            }
            let configured = obj
                .get(*key)
                .and_then(|v| v.as_str())
                .map(|s| !s.is_empty())
                .unwrap_or(false);
            obj.insert(
                format!("{}_configured", key),
                serde_json::Value::Bool(configured),
            );
            let masked = obj
                .get(*key)
                .and_then(|v| v.as_str())
                .map(mask_secret)
                .unwrap_or_default();
            obj.insert((*key).to_string(), serde_json::Value::String(masked));
        }

        obj.insert(
            "supported_cloud_types".to_string(),
            serde_json::json!(SUPPORTED_CLOUD_TYPES),
        );
    }

    Ok(value)
}

fn mask_secret(value: &str) -> String {
    // 固定长度掩码，避免泄露密钥的真实长度。
    if value.is_empty() {
        String::new()
    } else {
        "********".to_string()
    }
}

fn is_secret_mask(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|ch| ch == '*')
}

fn non_mask_secret(value: &serde_json::Value) -> Option<String> {
    non_empty_string(value).filter(|s| !is_secret_mask(s))
}

/// 认证字段必须先校验再落盘：一旦写入空用户名或登录层会拒绝的默认密码，
/// 用户会立刻被锁在门外，只能手工改文件或靠环境变量恢复。
fn validate_app_username(username: &str) -> Result<()> {
    let username = username.trim();
    if username.is_empty() {
        return Err(AppError::Validation("用户名不能为空".to_string()));
    }
    if username.len() > 64 {
        return Err(AppError::Validation(
            "用户名长度不能超过 64 个字符".to_string(),
        ));
    }
    if username.contains(':') {
        return Err(AppError::Validation(
            "用户名不能包含冒号，否则 HTTP Basic 认证无法解析".to_string(),
        ));
    }
    if username.chars().any(char::is_control) {
        return Err(AppError::Validation("用户名不能包含控制字符".to_string()));
    }
    Ok(())
}

fn validate_app_password(password: &str) -> Result<()> {
    if super::is_default_app_password(password) {
        return Err(AppError::Validation(
            "密码不能使用默认值 change-me（登录层会拒绝该值）".to_string(),
        ));
    }
    if password.len() > 512 {
        return Err(AppError::Validation(
            "密码长度不能超过 512 个字符".to_string(),
        ));
    }
    if password.chars().any(char::is_control) {
        return Err(AppError::Validation("密码不能包含控制字符".to_string()));
    }
    Ok(())
}

fn setting_secret(settings: &crate::models::Settings, key: &str) -> Option<String> {
    let value = match key {
        "app_password" => &settings.app_password,
        "aria2_secret" => &settings.aria2_secret,
        "quark_cookie" => &settings.quark_cookie,
        "quark_signin_cookie" => &settings.quark_signin_cookie,
        "pansou_api_url" => &settings.pansou_api_url,
        "tmdb_api_key" => &settings.tmdb_api_key,
        "wecom_bot_url" => &settings.wecom_bot_url,
        "bark_url" => &settings.bark_url,
        "wxpusher_app_token" => &settings.wxpusher_app_token,
        "telegram_bot_token" => &settings.telegram_bot_token,
        "telegram_bot_webhook_path_secret" => &settings.telegram_bot_webhook_path_secret,
        "telegram_bot_webhook_secret" => &settings.telegram_bot_webhook_secret,
        "gotify_token" => &settings.gotify_token,
        "pushplus_token" => &settings.pushplus_token,
        "serverchan_key" => &settings.serverchan_key,
        "webhook_secret" => &settings.webhook_secret,
        "webhook_previous_secret" => &settings.webhook_previous_secret,
        "browser_push_vapid_private_key" => &settings.browser_push_vapid_private_key,
        _ => return None,
    };
    Some(value.clone())
}

async fn get_setting_secret(
    State(state): State<Arc<SettingsState>>,
    Path(key): Path<String>,
) -> Result<Json<Response<SecretFieldResponse>>> {
    if !SECRET_KEYS.contains(&key.as_str()) {
        return Err(crate::error::AppError::NotFound(
            "设置字段不存在".to_string(),
        ));
    }

    let settings = state.store.get().await;
    // 剔除如 browser_push_subscriptions 这类结构化非字符串密钥，避免返回误导性的 200 ""。
    let value = setting_secret(&settings, &key).ok_or_else(|| {
        crate::error::AppError::NotFound("该设置字段不支持明文字符串读取".to_string())
    })?;
    Ok(Json(Response::ok(SecretFieldResponse { key, value })))
}

fn validate_optional_http_url(field: &str, value: &str, require_https: bool) -> Result<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if trimmed.chars().any(char::is_control) {
        return Err(AppError::Validation(format!("{field} 不能包含控制字符")));
    }
    let parsed = reqwest::Url::parse(trimmed)
        .map_err(|_| AppError::Validation(format!("{field} 不是合法的 URL")))?;
    let scheme_ok = if require_https {
        parsed.scheme() == "https"
    } else {
        matches!(parsed.scheme(), "http" | "https")
    };
    if !scheme_ok {
        return Err(AppError::Validation(format!(
            "{field} 必须使用 {}",
            if require_https {
                "https://"
            } else {
                "http:// 或 https://"
            }
        )));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::Validation(format!(
            "{field} 不允许内嵌用户名或密码"
        )));
    }
    if let Some(host) = parsed.host_str() {
        let ip_candidate = host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host);
        if let Ok(std::net::IpAddr::V4(v4)) = ip_candidate.parse::<std::net::IpAddr>() {
            if v4.is_link_local() {
                return Err(AppError::Validation(format!(
                    "{field} 不允许指向链路本地/云元数据地址"
                )));
            }
        }
    }
    Ok(())
}

fn clear_setting_secret(settings: &mut crate::models::Settings, key: &str) -> Result<()> {
    match key {
        "aria2_secret" => settings.aria2_secret.clear(),
        "quark_cookie" => settings.quark_cookie.clear(),
        "quark_signin_cookie" => settings.quark_signin_cookie.clear(),
        "pansou_api_url" => settings.pansou_api_url.clear(),
        "tmdb_api_key" => settings.tmdb_api_key.clear(),
        "wecom_bot_url" => settings.wecom_bot_url.clear(),
        "bark_url" => settings.bark_url.clear(),
        "wxpusher_app_token" => settings.wxpusher_app_token.clear(),
        "telegram_bot_token" => settings.telegram_bot_token.clear(),
        "telegram_bot_webhook_path_secret" => settings.telegram_bot_webhook_path_secret.clear(),
        "telegram_bot_webhook_secret" => settings.telegram_bot_webhook_secret.clear(),
        "gotify_token" => settings.gotify_token.clear(),
        "pushplus_token" => settings.pushplus_token.clear(),
        "serverchan_key" => settings.serverchan_key.clear(),
        "webhook_secret" => settings.webhook_secret.clear(),
        "webhook_previous_secret" => settings.webhook_previous_secret.clear(),
        "app_password" => {
            return Err(AppError::Validation(
                "不能清空管理员密码（登录层会拒绝空密码）".to_string(),
            ));
        }
        _ => {
            return Err(AppError::Validation(format!("不支持清空密钥字段: {key}")));
        }
    }
    Ok(())
}

fn non_empty_string(value: &serde_json::Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn string_value(value: &serde_json::Value) -> Option<String> {
    value.as_str().map(ToString::to_string)
}

fn integer_ids(value: &serde_json::Value) -> Option<Vec<i64>> {
    if let Some(items) = value.as_array() {
        return Some(items.iter().filter_map(serde_json::Value::as_i64).collect());
    }
    value.as_str().map(|items| {
        items
            .split(',')
            .filter_map(|item| item.trim().parse::<i64>().ok())
            .collect()
    })
}

/// 更新设置
/// 解析 Host 白名单输入：接受字符串数组或逗号/换行分隔的字符串；逐项去空白并
/// 丢弃空项，避免把空串写进白名单（空串会被 normalize 丢掉，但存着容易误解）。
fn parse_allowed_hosts(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str())
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect(),
        serde_json::Value::String(text) => text
            .split([',', '\n'])
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

async fn update_settings(
    State(state): State<Arc<SettingsState>>,
    headers: HeaderMap,
    Json(req): Json<serde_json::Map<String, serde_json::Value>>,
) -> Result<impl IntoResponse> {
    let previous = state.store.get().await;

    let mut secrets_to_clear: Vec<String> = Vec::new();
    for (key, value) in &req {
        match key.as_str() {
            "clear_secrets" => {
                let items = value.as_array().ok_or_else(|| {
                    AppError::Validation("clear_secrets 必须为字符串数组".to_string())
                })?;
                let mut probe = previous.clone();
                for item in items {
                    let field = item.as_str().map(str::trim).ok_or_else(|| {
                        AppError::Validation("clear_secrets 数组元素必须为字符串".to_string())
                    })?;
                    clear_setting_secret(&mut probe, field)?;
                    secrets_to_clear.push(field.to_string());
                }
            }
            "aria2_rpc_url" | "gotify_url" | "bark_url" => {
                if let Some(url) = value.as_str() {
                    if !is_secret_mask(url) {
                        validate_optional_http_url(key, url, false)?;
                    }
                }
            }
            "pansou_api_url" => {
                if let Some(url) = non_mask_secret(value) {
                    validate_optional_http_url(key, &url, false)?;
                }
            }
            "wecom_bot_url" | "telegram_bot_webhook_public_url" => {
                if let Some(url) = value.as_str() {
                    if !is_secret_mask(url) {
                        validate_optional_http_url(key, url, true)?;
                    }
                }
            }
            "allowed_hosts" => {
                // 自锁保护：白名单一旦不含当前请求的 Host，保存成功的下一秒起
                // UI 与 API 就全部 403，而白名单没有环境变量逃生舱，只能停服手改
                // settings.json。因此要求新列表必须覆盖发起本次修改的 Host。
                let entries = parse_allowed_hosts(value);
                if !entries.is_empty() && !super::host_is_allowed(&entries, &headers) {
                    let current = headers
                        .get(axum::http::header::HOST)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("<缺失>");
                    return Err(AppError::Validation(format!(
                        "Host 白名单不包含当前访问使用的 Host（{current}），保存后你将无法再访问本服务；请把它加入列表后再保存"
                    )));
                }
            }
            "app_username" => {
                if let Some(username) = value.as_str() {
                    validate_app_username(username)?;
                }
            }
            "app_password" => {
                if let Some(password) = non_mask_secret(value) {
                    validate_app_password(&password)?;
                }
            }
            _ => {}
        }
    }

    let updated = state
        .store
        .update(|settings| {
            for clear_key in &secrets_to_clear {
                let _ = clear_setting_secret(settings, clear_key);
            }
            // 只更新允许的字段
            for (key, value) in req {
                match key.as_str() {
                    "app_username" => {
                        if let Some(s) = value.as_str() {
                            settings.app_username = s.trim().to_string();
                        }
                    }
                    "app_password" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.app_password = s;
                        }
                    }
                    "trust_proxy_headers" => {
                        if let Some(b) = value.as_bool() {
                            settings.trust_proxy_headers = b;
                        }
                    }
                    "allowed_hosts" => {
                        settings.allowed_hosts = parse_allowed_hosts(&value);
                    }
                    "hsts_enabled" => {
                        if let Some(b) = value.as_bool() {
                            settings.hsts_enabled = b;
                        }
                    }
                    "pansou_api_url" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.pansou_api_url = s;
                        }
                    }
                    "metadata_provider" => {
                        if let Some(s) = string_value(&value) {
                            settings.metadata_provider = s;
                        }
                    }
                    "tmdb_api_key" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.tmdb_api_key = s;
                        }
                    }
                    "tmdb_language" => {
                        if let Some(s) = string_value(&value) {
                            settings.tmdb_language = s;
                        }
                    }
                    "subscription_check_interval_minutes" => {
                        if let Some(n) = value.as_i64() {
                            settings.subscription_check_interval_minutes =
                                normalize_check_interval_minutes(n);
                        }
                    }
                    "subscription_check_max_concurrency" => {
                        if let Some(n) = value.as_i64() {
                            settings.subscription_check_max_concurrency =
                                normalize_subscription_check_max_concurrency(n);
                        }
                    }
                    "external_api_max_concurrency" => {
                        if let Some(n) = value.as_i64() {
                            settings.external_api_max_concurrency =
                                normalize_external_api_max_concurrency(n);
                        }
                    }
                    "job_max_concurrency" => {
                        if let Some(n) = value.as_i64() {
                            settings.job_max_concurrency = normalize_job_max_concurrency(n);
                        }
                    }
                    "job_transfer_max_concurrency" => {
                        if let Some(n) = value.as_i64() {
                            settings.job_transfer_max_concurrency =
                                normalize_job_class_max_concurrency(n);
                        }
                    }
                    "job_metadata_max_concurrency" => {
                        if let Some(n) = value.as_i64() {
                            settings.job_metadata_max_concurrency =
                                normalize_job_class_max_concurrency(n);
                        }
                    }
                    "job_push_max_concurrency" => {
                        if let Some(n) = value.as_i64() {
                            settings.job_push_max_concurrency =
                                normalize_job_class_max_concurrency(n);
                        }
                    }
                    "job_maintenance_mode" => {
                        if let Some(enabled) = value.as_bool() {
                            settings.job_maintenance_mode = enabled;
                        }
                    }
                    "media_metadata_files_enabled" => {
                        if let Some(enabled) = value.as_bool() {
                            settings.media_metadata_files_enabled = enabled;
                        }
                    }
                    "aria2_batch_submit_limit" => {
                        if let Some(n) = value.as_i64() {
                            settings.aria2_batch_submit_limit =
                                normalize_aria2_batch_submit_limit(n);
                        }
                    }
                    "subscription_scheduler_enabled" => {
                        if let Some(b) = value.as_bool() {
                            settings.subscription_scheduler_enabled = b;
                        }
                    }
                    "auto_download_new_subscription_items" => {
                        if let Some(b) = value.as_bool() {
                            settings.auto_download_new_subscription_items = b;
                        }
                    }
                    "auto_source_switch_enabled" => {
                        if let Some(b) = value.as_bool() {
                            settings.auto_source_switch_enabled = b;
                        }
                    }
                    "auto_source_switch_mode" => {
                        if let Some(mode) = value.as_str() {
                            settings.auto_source_switch_mode = if mode == "apply" {
                                "apply".to_string()
                            } else {
                                "search_only".to_string()
                            };
                        }
                    }
                    "source_switch_min_score" => {
                        if let Some(n) = value.as_i64() {
                            settings.source_switch_min_score = n.clamp(0, 100) as i32;
                        }
                    }
                    "source_switch_min_score_delta" => {
                        if let Some(n) = value.as_i64() {
                            settings.source_switch_min_score_delta = n.clamp(0, 100) as i32;
                        }
                    }
                    "source_switch_failure_threshold" => {
                        if let Some(n) = value.as_i64() {
                            settings.source_switch_failure_threshold = n.clamp(1, 20) as i32;
                        }
                    }
                    "source_switch_cooldown_hours" => {
                        if let Some(n) = value.as_i64() {
                            settings.source_switch_cooldown_hours = n.clamp(1, 24 * 30) as i32;
                        }
                    }
                    "default_rename_template" => {
                        if let Some(s) = string_value(&value) {
                            settings.default_rename_template = s;
                        }
                    }
                    "rule_presets" => {
                        if let Ok(presets) = serde_json::from_value::<Vec<RulePreset>>(value) {
                            settings.rule_presets = presets;
                        }
                    }
                    "cloud_types" => {
                        if let Some(arr) = value.as_array() {
                            settings.cloud_types = arr
                                .iter()
                                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                .collect();
                        }
                    }
                    "quark_cookie" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.quark_cookie = s;
                        }
                    }
                    "quark_signin_cookie" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.quark_signin_cookie = s;
                        }
                    }
                    "quark_save_enabled" => {
                        if let Some(b) = value.as_bool() {
                            settings.quark_save_enabled = b;
                        }
                    }
                    "quark_signin_enabled" => {
                        if let Some(b) = value.as_bool() {
                            settings.quark_signin_enabled = b;
                        }
                    }
                    "quark_signin_hour" => {
                        if let Some(n) = value.as_i64() {
                            settings.quark_signin_hour = (n as i32).clamp(0, 23);
                        }
                    }
                    "quark_save_root" => {
                        if let Some(s) = string_value(&value) {
                            settings.quark_save_root = s;
                        }
                    }
                    "quark_save_movie_dir" => {
                        if let Some(s) = string_value(&value) {
                            settings.quark_save_movie_dir = s;
                        }
                    }
                    "quark_save_series_dir" => {
                        if let Some(s) = string_value(&value) {
                            settings.quark_save_series_dir = s;
                        }
                    }
                    "quark_save_anime_dir" => {
                        if let Some(s) = string_value(&value) {
                            settings.quark_save_anime_dir = s;
                        }
                    }
                    "custom_categories" => {
                        if let Ok(categories) = serde_json::from_value::<Vec<CustomCategory>>(value)
                        {
                            settings.custom_categories = categories;
                        }
                    }
                    "aria2_rpc_url" => {
                        if let Some(s) = string_value(&value) {
                            settings.aria2_rpc_url = s;
                        }
                    }
                    "aria2_secret" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.aria2_secret = s;
                        }
                    }
                    "aria2_movie_dir" => {
                        if let Some(s) = string_value(&value) {
                            settings.aria2_movie_dir = s;
                        }
                    }
                    "aria2_series_dir" => {
                        if let Some(s) = string_value(&value) {
                            settings.aria2_series_dir = s;
                        }
                    }
                    "aria2_anime_dir" => {
                        if let Some(s) = string_value(&value) {
                            settings.aria2_anime_dir = s;
                        }
                    }
                    "wecom_bot_url" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.wecom_bot_url = s.to_string();
                        }
                    }
                    "wxpusher_app_token" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.wxpusher_app_token = s;
                        }
                    }
                    "wxpusher_uids" => {
                        if let Some(s) = string_value(&value) {
                            settings.wxpusher_uids = s;
                        }
                    }
                    "telegram_bot_token" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.telegram_bot_token = s;
                        }
                    }
                    "telegram_chat_id" => {
                        if let Some(s) = value.as_str() {
                            settings.telegram_chat_id = s.to_string();
                        }
                    }
                    "telegram_bot_mode" => {
                        if let Some(mode) = value.as_str() {
                            settings.telegram_bot_mode = match mode {
                                "long_polling" => "long_polling",
                                "webhook" => "webhook",
                                _ => "disabled",
                            }
                            .to_string();
                        }
                    }
                    "telegram_bot_allowed_user_ids" => {
                        if let Some(ids) = integer_ids(&value) {
                            settings.telegram_bot_allowed_user_ids = ids;
                        }
                    }
                    "telegram_bot_allowed_chat_ids" => {
                        if let Some(ids) = integer_ids(&value) {
                            settings.telegram_bot_allowed_chat_ids = ids;
                        }
                    }
                    "telegram_bot_private_only" => {
                        if let Some(enabled) = value.as_bool() {
                            settings.telegram_bot_private_only = enabled;
                        }
                    }
                    "telegram_bot_webhook_public_url" => {
                        if let Some(url) = value.as_str() {
                            settings.telegram_bot_webhook_public_url =
                                url.trim_end_matches('/').to_string();
                        }
                    }
                    "telegram_bot_webhook_path_secret" => {
                        if let Some(secret) = non_mask_secret(&value) {
                            settings.telegram_bot_webhook_path_secret = secret;
                        }
                    }
                    "telegram_bot_webhook_secret" => {
                        if let Some(secret) = non_mask_secret(&value) {
                            settings.telegram_bot_webhook_secret = secret;
                        }
                    }
                    "bark_url" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.bark_url = s;
                        }
                    }
                    "gotify_url" => {
                        if let Some(s) = string_value(&value) {
                            settings.gotify_url = s;
                        }
                    }
                    "gotify_token" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.gotify_token = s;
                        }
                    }
                    "pushplus_token" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.pushplus_token = s;
                        }
                    }
                    "serverchan_key" => {
                        if let Some(s) = non_mask_secret(&value) {
                            settings.serverchan_key = s;
                        }
                    }
                    "dashboard_widgets" => {
                        if let Ok(items) = serde_json::from_value::<Vec<String>>(value.clone()) {
                            settings.dashboard_widgets = items
                                .into_iter()
                                .filter(|item| DASHBOARD_WIDGET_IDS.contains(&item.as_str()))
                                .collect();
                        }
                    }
                    "browser_push_subject" => {
                        if let Some(value) = value.as_str() {
                            settings.browser_push_subject = value.chars().take(200).collect();
                        }
                    }
                    "webhook_enabled" => {
                        if let Some(value) = value.as_bool() {
                            settings.webhook_enabled = value;
                        }
                    }
                    "webhook_urls" => {
                        if let Ok(items) = serde_json::from_value::<Vec<String>>(value.clone()) {
                            settings.webhook_urls = items
                                .into_iter()
                                .filter(|url| {
                                    url.starts_with("https://") || url.starts_with("http://")
                                })
                                .take(5)
                                .collect();
                        }
                    }
                    "webhook_secret" => {
                        if let Some(value) = non_mask_secret(&value) {
                            settings.webhook_secret = value;
                        }
                    }
                    "push_event_routes" => {
                        if let Ok(routes) = serde_json::from_value(value.clone()) {
                            settings.push_event_routes = routes;
                        }
                    }
                    "push_min_level" => {
                        if let Some(text) = value.as_str() {
                            settings.push_min_level = text.to_string();
                        }
                    }
                    "push_quiet_hours_enabled" => {
                        if let Some(v) = value.as_bool() {
                            settings.push_quiet_hours_enabled = v;
                        }
                    }
                    "push_quiet_start_hour" => {
                        if let Some(v) = value.as_u64() {
                            settings.push_quiet_start_hour = v.min(23) as u8;
                        }
                    }
                    "push_quiet_end_hour" => {
                        if let Some(v) = value.as_u64() {
                            settings.push_quiet_end_hour = v.min(23) as u8;
                        }
                    }
                    "push_quiet_allow_error" => {
                        if let Some(v) = value.as_bool() {
                            settings.push_quiet_allow_error = v;
                        }
                    }
                    "push_dedup_window_seconds" => {
                        if let Some(v) = value.as_i64() {
                            settings.push_dedup_window_seconds = v.clamp(0, 86_400);
                        }
                    }
                    "push_digest_enabled" => {
                        if let Some(v) = value.as_bool() {
                            settings.push_digest_enabled = v;
                        }
                    }
                    "push_digest_window_minutes" => {
                        if let Some(v) = value.as_i64() {
                            settings.push_digest_window_minutes = v.clamp(1, 1_440);
                        }
                    }
                    "push_title_template" => {
                        if let Some(v) = value.as_str() {
                            settings.push_title_template = v.chars().take(200).collect();
                        }
                    }
                    "push_message_template" => {
                        if let Some(v) = value.as_str() {
                            settings.push_message_template = v.chars().take(2_000).collect();
                        }
                    }
                    "push_on_update" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_on_update = b;
                        }
                    }
                    "push_on_failed" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_on_failed = b;
                        }
                    }
                    "push_on_completed" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_on_completed = b;
                        }
                    }
                    "push_on_save" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_on_save = b;
                        }
                    }
                    "push_on_download_completed" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_on_download_completed = b;
                        }
                    }
                    "push_on_quark_signin" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_on_quark_signin = b;
                        }
                    }
                    "push_silent" => {
                        if let Some(b) = value.as_bool() {
                            settings.push_silent = b;
                        }
                    }
                    _ => {} // 忽略未知字段
                }
            }
        })
        .await?;

    // 双调度器 reload 独立执行并汇总错误，避免第一个失败时跳过第二个。
    let mut reload_errors = Vec::new();
    if previous.subscription_scheduler_enabled != updated.subscription_scheduler_enabled
        || previous.subscription_check_interval_minutes
            != updated.subscription_check_interval_minutes
        || previous.quark_cookie != updated.quark_cookie
    {
        if let Err(err) = state.scheduler.reload().await {
            reload_errors.push(format!("订阅调度器重载失败: {err}"));
        }
    }
    if previous.quark_signin_enabled != updated.quark_signin_enabled
        || previous.quark_signin_hour != updated.quark_signin_hour
        || previous.quark_cookie != updated.quark_cookie
        || previous.quark_signin_cookie != updated.quark_signin_cookie
    {
        if let Err(err) = state.quark_signin_scheduler.reload().await {
            reload_errors.push(format!("签到调度器重载失败: {err}"));
        }
    }
    if !reload_errors.is_empty() {
        return Err(AppError::Internal(reload_errors.join("；")));
    }

    Ok(Json(Response::ok(public_settings(updated)?)))
}

/// 创建设置路由
pub fn routes(
    store: Arc<SettingsStore>,
    scheduler: Arc<SubscriptionScheduler>,
    quark_signin_scheduler: Arc<QuarkSigninScheduler>,
) -> Router {
    let state = Arc::new(SettingsState {
        store,
        scheduler,
        quark_signin_scheduler,
    });

    Router::new()
        .route("/api/settings", get(get_settings))
        .route("/api/settings", post(update_settings))
        .route("/api/settings/schema", get(get_settings_schema))
        .route("/api/settings/secret/{key}", get(get_setting_secret))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn settings_schema_has_unique_fields_and_secret_flags() {
        let schema = settings_schema();
        let mut keys = HashSet::new();
        for field in &schema.fields {
            assert!(
                keys.insert(field.key),
                "duplicate setting field {}",
                field.key
            );
            if SECRET_KEYS.contains(&field.key) {
                assert!(field.secret, "{} must be marked secret", field.key);
            }
        }

        for key in SECRET_KEYS {
            assert!(
                schema.fields.iter().any(|field| field.key == *key),
                "secret key {} missing from schema",
                key
            );
        }
    }

    #[test]
    fn mask_secret_uses_fixed_length() {
        assert_eq!(mask_secret("short"), "********");
        assert_eq!(
            mask_secret("a-very-long-secret-value-with-many-characters"),
            "********"
        );
        assert_eq!(mask_secret(""), "");
    }

    #[test]
    fn masked_secret_round_trip_does_not_overwrite_real_secret() {
        // 前端把掩码值原样回传时，不应覆盖真实密钥
        let masked = mask_secret("real-secret-value");
        assert!(is_secret_mask(&masked));
        assert_eq!(non_mask_secret(&serde_json::json!(masked)), None);
        // 真实的新密钥仍可通过
        assert_eq!(
            non_mask_secret(&serde_json::json!("new-secret")),
            Some("new-secret".to_string())
        );
    }

    #[test]
    fn app_username_rejects_values_that_break_basic_auth() {
        assert!(validate_app_username("admin").is_ok());
        assert!(validate_app_username("  media-user  ").is_ok());
        assert!(validate_app_username("").is_err());
        assert!(validate_app_username("   ").is_err());
        assert!(validate_app_username("user:name").is_err());
        assert!(validate_app_username("user\nname").is_err());
        assert!(validate_app_username(&"a".repeat(65)).is_err());
    }

    #[test]
    fn app_password_rejects_auth_blocked_or_unusable_values() {
        assert!(validate_app_password("s3cure-password-2026!").is_ok());
        assert!(validate_app_password("change-me").is_err());
        assert!(validate_app_password("pass\nword").is_err());
        assert!(validate_app_password(&"a".repeat(513)).is_err());
    }
}

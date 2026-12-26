use crate::error::{AppError, Result};
use serde::Deserialize;
use std::path::PathBuf;

/// 应用配置
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// 服务器配置
    pub server: ServerConfig,
    /// 数据目录
    pub data_dir: PathBuf,
}

/// 服务器配置
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    /// 监听地址
    pub host: String,
    /// 监听端口
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 56001,
            },
            data_dir: PathBuf::from("./data"),
        }
    }
}

impl Config {
    /// 从环境变量加载配置
    pub fn load() -> Result<Self> {
        let mut config = Self::default();

        // 环境变量覆盖
        if let Ok(host) = std::env::var("SERVER_HOST") {
            let trimmed = host.trim();
            if trimmed.eq_ignore_ascii_case("localhost") {
                config.server.host = "127.0.0.1".to_string();
            } else {
                trimmed.parse::<std::net::IpAddr>().map_err(|e| {
                    AppError::Config(format!(
                        "Invalid SERVER_HOST '{}': {}（必须为合法 IP 地址或 localhost，拒绝回退到 0.0.0.0）",
                        trimmed, e
                    ))
                })?;
                config.server.host = trimmed.to_string();
            }
        }
        if let Ok(port) = std::env::var("SERVER_PORT") {
            config.server.port = port
                .parse()
                .map_err(|e| AppError::Config(format!("Invalid SERVER_PORT: {}", e)))?;
        }
        if let Ok(data_dir) = std::env::var("DATA_DIR") {
            config.data_dir = PathBuf::from(data_dir);
        }

        Ok(config)
    }
}

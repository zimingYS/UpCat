//! 应用配置加载与 fail-fast 校验。
//!
//! 配置来源为后端环境变量（可选经 `.env` 兜底）。必需项缺失时返回可读错误，
//! 由启动流程打印缺失项并非 0 退出，不 panic。敏感值（`DATABASE_URL`）
//! 在 `Debug` 输出中脱敏，禁止进入日志。

use std::fmt;
use thiserror::Error;

/// 运行时配置（只读）。
#[derive(Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub app_host: String,
    pub app_port: u16,
    pub rust_log: String,
    pub database_url: String,
    pub database_max_connections: u32,
    pub database_connect_timeout_seconds: u64,
    pub storage_root: String,
    pub max_document_size_mb: u64,
    pub max_image_size_mb: u64,
    pub cors_allowed_origins: Vec<String>,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("app_env", &self.app_env)
            .field("app_host", &self.app_host)
            .field("app_port", &self.app_port)
            .field("rust_log", &self.rust_log)
            .field("database_url", &"<redacted>")
            .field("database_max_connections", &self.database_max_connections)
            .field(
                "database_connect_timeout_seconds",
                &self.database_connect_timeout_seconds,
            )
            .field("storage_root", &self.storage_root)
            .field("max_document_size_mb", &self.max_document_size_mb)
            .field("max_image_size_mb", &self.max_image_size_mb)
            .field("cors_allowed_origins", &self.cors_allowed_origins)
            .finish()
    }
}

/// 配置加载错误。
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("缺少必需配置项 {name}，请在后端环境变量或 .env 中设置（{hint}）")]
    MissingRequired { name: String, hint: String },
    #[error("配置项 {name} 取值非法：{reason}")]
    InvalidValue { name: String, reason: String },
}

impl AppConfig {
    /// 从进程环境变量加载（先尝试 `.env` 兜底）。
    pub fn from_env() -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv();
        Self::from_vars(|key| std::env::var(key).ok())
    }

    /// 从任意键值来源加载，便于单元测试与替换注入。
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = required(
            &get,
            "DATABASE_URL",
            "示例：postgres://user:pass@localhost:5432/campuslife",
        )?;

        Ok(Self {
            app_env: optional(&get, "APP_ENV", "development"),
            app_host: optional(&get, "APP_HOST", "127.0.0.1"),
            app_port: parse_number(&get, "APP_PORT", 8080u16)?,
            rust_log: optional(&get, "RUST_LOG", "info,tower_http=info"),
            database_url,
            database_max_connections: parse_number(&get, "DATABASE_MAX_CONNECTIONS", 10u32)?,
            database_connect_timeout_seconds: parse_number(
                &get,
                "DATABASE_CONNECT_TIMEOUT_SECONDS",
                5u64,
            )?,
            storage_root: optional(&get, "STORAGE_ROOT", "./storage"),
            max_document_size_mb: parse_number(&get, "MAX_DOCUMENT_SIZE_MB", 20u64)?,
            max_image_size_mb: parse_number(&get, "MAX_IMAGE_SIZE_MB", 5u64)?,
            cors_allowed_origins: parse_list(&get, "CORS_ALLOWED_ORIGINS"),
        })
    }
}

fn required<F: Fn(&str) -> Option<String>>(
    get: &F,
    name: &str,
    hint: &str,
) -> Result<String, ConfigError> {
    match get(name) {
        Some(value) if !value.trim().is_empty() => Ok(value.trim().to_string()),
        _ => Err(ConfigError::MissingRequired {
            name: name.to_string(),
            hint: hint.to_string(),
        }),
    }
}

fn optional<F: Fn(&str) -> Option<String>>(get: &F, name: &str, default: &str) -> String {
    match get(name) {
        Some(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => default.to_string(),
    }
}

fn parse_number<F, T>(get: &F, name: &str, default: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr,
    T::Err: fmt::Display,
{
    match get(name) {
        Some(value) if !value.trim().is_empty() => {
            value
                .trim()
                .parse::<T>()
                .map_err(|err| ConfigError::InvalidValue {
                    name: name.to_string(),
                    reason: err.to_string(),
                })
        }
        _ => Ok(default),
    }
}

fn parse_list<F: Fn(&str) -> Option<String>>(get: &F, name: &str) -> Vec<String> {
    match get(name) {
        Some(value) => value
            .split(',')
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect(),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn load(pairs: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        AppConfig::from_vars(|key| map.get(key).cloned())
    }

    const FAKE_URL: &str = "postgres://demo:demo@localhost:5432/demo";

    #[test]
    fn missing_database_url_reports_item_name() {
        let err = load(&[]).unwrap_err();
        match err {
            ConfigError::MissingRequired { name, .. } => assert_eq!(name, "DATABASE_URL"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn missing_optional_uses_defaults() {
        let config = load(&[("DATABASE_URL", FAKE_URL)]).unwrap();
        assert_eq!(config.app_env, "development");
        assert_eq!(config.app_host, "127.0.0.1");
        assert_eq!(config.app_port, 8080);
        assert_eq!(config.database_max_connections, 10);
        assert_eq!(config.database_connect_timeout_seconds, 5);
        assert_eq!(config.max_document_size_mb, 20);
        assert!(config.cors_allowed_origins.is_empty());
    }

    #[test]
    fn invalid_port_reports_error() {
        let err = load(&[("DATABASE_URL", FAKE_URL), ("APP_PORT", "not-a-number")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "APP_PORT"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn cors_list_is_parsed_and_trimmed() {
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            (
                "CORS_ALLOWED_ORIGINS",
                "http://localhost:5173, http://localhost:4173",
            ),
        ])
        .unwrap();
        assert_eq!(
            config.cors_allowed_origins,
            vec![
                "http://localhost:5173".to_string(),
                "http://localhost:4173".to_string()
            ]
        );
    }

    #[test]
    fn debug_output_redacts_database_url() {
        let config = load(&[("DATABASE_URL", "postgres://user:secret@db")]).unwrap();
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("secret"));
        assert!(rendered.contains("<redacted>"));
    }
}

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
    /// 会话/令牌有效期（秒）。
    pub auth_token_ttl_seconds: u64,
    /// Argon2 内存代价（KiB）。
    pub auth_argon2_memory_kib: u32,
    /// Argon2 迭代次数。
    pub auth_argon2_iterations: u32,
    /// Argon2 并行度。
    pub auth_argon2_parallelism: u32,
    /// 图形验证码开关（默认开启；关闭时登录忽略验证码字段）。
    pub captcha_enabled: bool,
    /// 图形验证码有效期（秒）。
    pub captcha_ttl_seconds: u64,
    /// 图形验证码长度（字符数）。
    pub captcha_length: usize,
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
            .field("auth_token_ttl_seconds", &self.auth_token_ttl_seconds)
            .field("auth_argon2_memory_kib", &self.auth_argon2_memory_kib)
            .field("auth_argon2_iterations", &self.auth_argon2_iterations)
            .field("auth_argon2_parallelism", &self.auth_argon2_parallelism)
            .field("captcha_enabled", &self.captcha_enabled)
            .field("captcha_ttl_seconds", &self.captcha_ttl_seconds)
            .field("captcha_length", &self.captcha_length)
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

/// 认证相关安全默认值（待用户确认；缺失时采用并如实标注）。
const DEFAULT_AUTH_TOKEN_TTL_SECONDS: u64 = 86_400;
const MIN_AUTH_TOKEN_TTL_SECONDS: u64 = 60;
const DEFAULT_AUTH_ARGON2_MEMORY_KIB: u32 = 19_456;
const MIN_AUTH_ARGON2_MEMORY_KIB: u32 = 8_192;
const DEFAULT_AUTH_ARGON2_ITERATIONS: u32 = 2;
const MIN_AUTH_ARGON2_ITERATIONS: u32 = 1;
const DEFAULT_AUTH_ARGON2_PARALLELISM: u32 = 1;
const MIN_AUTH_ARGON2_PARALLELISM: u32 = 1;

// 图形验证码默认值（安全默认：默认开启）。
const DEFAULT_CAPTCHA_ENABLED: bool = true;
const DEFAULT_CAPTCHA_TTL_SECONDS: u64 = 300;
const MIN_CAPTCHA_TTL_SECONDS: u64 = 60;
const DEFAULT_CAPTCHA_LENGTH: usize = 4;
const MIN_CAPTCHA_LENGTH: usize = 4;
const MAX_CAPTCHA_LENGTH: usize = 6;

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
            auth_token_ttl_seconds: parse_bounded(
                &get,
                "AUTH_TOKEN_TTL_SECONDS",
                DEFAULT_AUTH_TOKEN_TTL_SECONDS,
                MIN_AUTH_TOKEN_TTL_SECONDS,
            )?,
            auth_argon2_memory_kib: parse_bounded(
                &get,
                "AUTH_ARGON2_MEMORY_KIB",
                DEFAULT_AUTH_ARGON2_MEMORY_KIB,
                MIN_AUTH_ARGON2_MEMORY_KIB,
            )?,
            auth_argon2_iterations: parse_bounded(
                &get,
                "AUTH_ARGON2_ITERATIONS",
                DEFAULT_AUTH_ARGON2_ITERATIONS,
                MIN_AUTH_ARGON2_ITERATIONS,
            )?,
            auth_argon2_parallelism: parse_bounded(
                &get,
                "AUTH_ARGON2_PARALLELISM",
                DEFAULT_AUTH_ARGON2_PARALLELISM,
                MIN_AUTH_ARGON2_PARALLELISM,
            )?,
            captcha_enabled: parse_bool(&get, "CAPTCHA_ENABLED", DEFAULT_CAPTCHA_ENABLED)?,
            captcha_ttl_seconds: parse_bounded(
                &get,
                "CAPTCHA_TTL_SECONDS",
                DEFAULT_CAPTCHA_TTL_SECONDS,
                MIN_CAPTCHA_TTL_SECONDS,
            )?,
            captcha_length: parse_ranged(
                &get,
                "CAPTCHA_LENGTH",
                DEFAULT_CAPTCHA_LENGTH,
                MIN_CAPTCHA_LENGTH,
                MAX_CAPTCHA_LENGTH,
            )?,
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

/// 解析数值并校验不低于安全基线（`min`）。
fn parse_bounded<F, T>(get: &F, name: &str, default: T, min: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr + PartialOrd + fmt::Display,
    T::Err: fmt::Display,
{
    let value = parse_number(get, name, default)?;
    if value < min {
        return Err(ConfigError::InvalidValue {
            name: name.to_string(),
            reason: format!("不得低于安全基线 {min}，当前值 {value}"),
        });
    }
    Ok(value)
}

/// 解析布尔开关（`true`/`false`，大小写不敏感）；空值取默认。
fn parse_bool<F: Fn(&str) -> Option<String>>(
    get: &F,
    name: &str,
    default: bool,
) -> Result<bool, ConfigError> {
    match get(name) {
        Some(value) if !value.trim().is_empty() => match value.trim().to_ascii_lowercase().as_str()
        {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(ConfigError::InvalidValue {
                name: name.to_string(),
                reason: format!("仅允许 true/false，当前值 {other}"),
            }),
        },
        _ => Ok(default),
    }
}

/// 解析数值并校验落在 `[min, max]` 闭区间内。
fn parse_ranged<F, T>(get: &F, name: &str, default: T, min: T, max: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr + PartialOrd + fmt::Display,
    T::Err: fmt::Display,
{
    let value = parse_number(get, name, default)?;
    if value < min || value > max {
        return Err(ConfigError::InvalidValue {
            name: name.to_string(),
            reason: format!("必须在 {min}..={max} 之间，当前值 {value}"),
        });
    }
    Ok(value)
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
        // 认证默认值（待确认，先采用安全默认）。
        assert_eq!(config.auth_token_ttl_seconds, 86_400);
        assert_eq!(config.auth_argon2_memory_kib, 19_456);
        assert_eq!(config.auth_argon2_iterations, 2);
        assert_eq!(config.auth_argon2_parallelism, 1);
        // 图形验证码默认值（默认开启）。
        assert!(config.captcha_enabled);
        assert_eq!(config.captcha_ttl_seconds, 300);
        assert_eq!(config.captcha_length, 4);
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
    fn auth_values_below_baseline_are_rejected() {
        let err =
            load(&[("DATABASE_URL", FAKE_URL), ("AUTH_TOKEN_TTL_SECONDS", "10")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "AUTH_TOKEN_TTL_SECONDS"),
            other => panic!("unexpected error: {other:?}"),
        }

        let err = load(&[("DATABASE_URL", FAKE_URL), ("AUTH_ARGON2_ITERATIONS", "0")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "AUTH_ARGON2_ITERATIONS"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn auth_values_can_be_overridden() {
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("AUTH_TOKEN_TTL_SECONDS", "3600"),
            ("AUTH_ARGON2_MEMORY_KIB", "16384"),
        ])
        .unwrap();
        assert_eq!(config.auth_token_ttl_seconds, 3600);
        assert_eq!(config.auth_argon2_memory_kib, 16384);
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

    #[test]
    fn captcha_ttl_below_baseline_is_rejected() {
        let err = load(&[("DATABASE_URL", FAKE_URL), ("CAPTCHA_TTL_SECONDS", "59")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CAPTCHA_TTL_SECONDS"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn captcha_length_out_of_range_is_rejected() {
        for invalid in ["3", "7"] {
            let err = load(&[("DATABASE_URL", FAKE_URL), ("CAPTCHA_LENGTH", invalid)]).unwrap_err();
            match err {
                ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CAPTCHA_LENGTH"),
                other => panic!("unexpected error: {other:?}"),
            }
        }
    }

    #[test]
    fn captcha_values_parse_and_debug_has_no_sensitive_answer() {
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("CAPTCHA_ENABLED", "false"),
            ("CAPTCHA_TTL_SECONDS", "120"),
            ("CAPTCHA_LENGTH", "5"),
        ])
        .unwrap();
        assert!(!config.captcha_enabled);
        assert_eq!(config.captcha_ttl_seconds, 120);
        assert_eq!(config.captcha_length, 5);

        // Debug 输出仅含开关与数值，不含任何答案/密钥类敏感字段。
        let rendered = format!("{config:?}");
        assert!(rendered.contains("captcha_enabled"));
        assert!(rendered.contains("captcha_ttl_seconds"));
        assert!(rendered.contains("captcha_length"));
        assert!(!rendered.to_lowercase().contains("answer"));
    }

    #[test]
    fn invalid_captcha_enabled_value_is_rejected() {
        let err = load(&[("DATABASE_URL", FAKE_URL), ("CAPTCHA_ENABLED", "yes")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CAPTCHA_ENABLED"),
            other => panic!("unexpected error: {other:?}"),
        }
    }
}

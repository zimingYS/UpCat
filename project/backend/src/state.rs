//! 应用共享状态。
//!
//! Handler 只能通过 `State<AppState>` 读取配置与连接池，不得自行读取环境变量
//! 或创建连接池。

use std::sync::Arc;

use crate::config::AppConfig;
use crate::infrastructure::database;

/// 只读共享状态。
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<sqlx::PgPool>,
}

impl AppState {
    /// 同步装配状态；创建惰性连接池，不阻塞、不发起真实连接。
    pub fn new(config: AppConfig) -> Self {
        let db = database::create_lazy_pool(&config);
        Self {
            config: Arc::new(config),
            db,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_with(url: &str) -> AppConfig {
        AppConfig::from_vars(|key| (key == "DATABASE_URL").then(|| url.to_string())).unwrap()
    }

    // 惰性连接池的创建需要 Tokio 运行时上下文（与 `#[tokio::main]` 启动环境一致）。
    #[tokio::test]
    async fn new_builds_lazy_pool_without_connecting() {
        let state = AppState::new(config_with("postgres://demo:demo@localhost:5432/demo"));
        assert!(state.db.is_some());
        assert_eq!(state.config.app_port, 8080);
    }

    #[test]
    fn blank_url_is_rejected_at_config_layer() {
        let err = AppConfig::from_vars(|key| (key == "DATABASE_URL").then(|| "  ".to_string()))
            .unwrap_err();
        assert!(matches!(
            err,
            crate::config::ConfigError::MissingRequired { .. }
        ));
    }
}

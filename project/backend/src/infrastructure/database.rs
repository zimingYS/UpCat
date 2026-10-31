//! PostgreSQL 连接池与迁移机制。

use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::config::AppConfig;

/// 创建惰性连接池：不做实际网络连接，数据库不可用时仍可启动。
pub fn create_lazy_pool(config: &AppConfig) -> Option<PgPool> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(config.database_connect_timeout_seconds))
        .connect_lazy(&config.database_url)
        .ok()
}

/// 执行编译期嵌入的 SQLx 迁移（`migrations/`）。
///
/// 迁移来源唯一：仅此函数负责执行迁移，不额外依赖 CLI 手工迁移。
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(url: &str) -> AppConfig {
        AppConfig::from_vars(|key| (key == "DATABASE_URL").then(|| url.to_string())).unwrap()
    }

    // 惰性连接池的创建需要 Tokio 运行时上下文（与 `#[tokio::main]` 启动环境一致）。
    #[tokio::test]
    async fn lazy_pool_is_created_without_connecting() {
        let pool = create_lazy_pool(&config("postgres://demo:demo@localhost:5432/demo"));
        assert!(pool.is_some());
    }
}

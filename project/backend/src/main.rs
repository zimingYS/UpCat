//! CampusLife 后端启动入口（装配与编排，不含业务逻辑）。

use std::process::ExitCode;

use tracing_subscriber::EnvFilter;

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::infrastructure::database;
use backend::state::AppState;

#[tokio::main]
async fn main() -> ExitCode {
    let config = match AppConfig::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("配置加载失败：{err}");
            return ExitCode::from(1);
        }
    };

    init_tracing(&config.rust_log);

    let state = AppState::new(config);

    match state.db.as_ref() {
        Some(pool) => match database::run_migrations(pool).await {
            Ok(()) => tracing::info!("数据库迁移检查完成"),
            Err(err) => {
                // 迁移失败记录原因并继续启动，健康检查会如实反映数据库状态。
                tracing::warn!(error = %err, "数据库迁移失败或数据库不可用，继续启动");
            }
        },
        None => tracing::warn!("未初始化数据库连接池，跳过迁移"),
    }

    let app = build_router(state.clone());
    let address = format!("{}:{}", state.config.app_host, state.config.app_port);

    let listener = match tokio::net::TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("监听 {address} 失败：{err}");
            return ExitCode::from(1);
        }
    };

    tracing::info!(
        address = %address,
        env = %state.config.app_env,
        "CampusLife 后端已启动"
    );

    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("服务运行失败：{err}");
        return ExitCode::from(1);
    }

    ExitCode::SUCCESS
}

fn init_tracing(rust_log: &str) {
    let filter = EnvFilter::try_new(rust_log).unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

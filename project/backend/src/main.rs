//! CampusLife 后端启动入口（装配与编排，不含业务逻辑）。

use std::process::ExitCode;

use tracing_subscriber::EnvFilter;

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::infrastructure::database;
use backend::infrastructure::password::Argon2PasswordHasher;
use backend::seed::seed_demo;
use backend::state::AppState;
use backend::worker::ingestion::IngestionWorker;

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
        Some(pool) => {
            match database::run_migrations(pool).await {
                Ok(()) => tracing::info!("数据库迁移检查完成"),
                Err(err) => {
                    // 迁移失败记录原因并继续启动，健康检查会如实反映数据库状态。
                    tracing::warn!(error = %err, "数据库迁移失败或数据库不可用，继续启动");
                }
            }
            maybe_seed_demo(&state, pool).await;
        }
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

    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    if state.config.ingestion_worker_enabled {
        let worker = IngestionWorker::new(
            state.ingestion.clone(),
            state.config.ingestion_worker_concurrency,
            state.config.ingestion_poll_interval_ms,
            state.config.ingestion_stale_seconds,
        );
        tokio::spawn(worker.run(shutdown_rx));
    } else {
        tracing::info!("入库 Worker 已禁用（INGESTION_WORKER_ENABLED=false）");
    }

    if let Err(err) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(shutdown_tx))
        .await
    {
        eprintln!("服务运行失败：{err}");
        return ExitCode::from(1);
    }

    ExitCode::SUCCESS
}

/// 按 `SEED_DEMO_ON_START` 开关装载演示初始数据（幂等；失败仅告警不阻断启动）。
async fn maybe_seed_demo(state: &AppState, pool: &sqlx::PgPool) {
    if !state.config.seed_demo_on_start {
        return;
    }
    let hasher = Argon2PasswordHasher::from_config(&state.config);
    match seed_demo(pool, &hasher).await {
        Ok(summary) => tracing::info!(
            school = %summary.school_name,
            courses = summary.courses,
            categories = summary.categories,
            ticket_no = %summary.ticket_no,
            "演示初始数据装载完成（SEED_DEMO_ON_START=true，幂等）"
        ),
        Err(err) => tracing::warn!(
            error = %err,
            "演示初始数据装载失败（不影响启动；可手动执行 cargo run --bin seed_demo 重试）"
        ),
    }
}

/// 等待 `Ctrl+C` 或 `SIGTERM`，然后通知 Worker 停止领取。
async fn shutdown_signal(shutdown_tx: tokio::sync::watch::Sender<bool>) {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    let _ = shutdown_tx.send(true);
    tracing::info!("收到停机信号，正在优雅退出");
}

fn init_tracing(rust_log: &str) {
    let filter = EnvFilter::try_new(rust_log).unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

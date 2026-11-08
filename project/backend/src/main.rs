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

    // 仅迁移模式（make db-sync）：执行迁移后立即退出，不播种、不起服务。
    // sqlx 迁移编译期内嵌于二进制，「先同步数据库再构建」必须用最新后端镜像执行本模式。
    if matches!(
        std::env::var("MIGRATE_ONLY").as_deref(),
        Ok("1") | Ok("true")
    ) {
        return migrate_only(&state).await;
    }

    match state.db.as_ref() {
        Some(pool) => {
            match database::run_migrations(pool).await {
                Ok(()) => tracing::info!("数据库迁移检查完成"),
                Err(err) => {
                    // sqlx 迁移按版本顺序在事务里执行：任一版本失败会中止其后全部迁移，
                    // 留下「表结构落后于代码」的半迁移状态（典型症状：登录等接口 500，
                    // 报错指向后续迁移才新增的列）。种子脚本也不能替代结构迁移。
                    // 这里保留「数据库暂不可用时进程仍可启动」的既有行为，
                    // 但必须按 ERROR 报警并明确说明后续迁移被跳过。
                    // 注意 /health 是进程级探针，不反映 schema 状态；排障以此日志为准，
                    // 或直接查 _sqlx_migrations 的最大 version。
                    tracing::error!(
                        error = %err,
                        "数据库迁移失败：后续版本迁移已跳过，表结构可能与代码不一致（请检查 _sqlx_migrations）"
                    );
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

/// 仅执行数据库迁移后退出（供编排层「先同步数据库再构建」调用）。
///
/// 退出码：0 = 同步成功；1 = 未配置数据库或迁移失败（调用方据此中断构建）。
async fn migrate_only(state: &AppState) -> ExitCode {
    let Some(pool) = state.db.as_ref() else {
        eprintln!("MIGRATE_ONLY=1 但未配置 DATABASE_URL，无法同步数据库");
        return ExitCode::from(1);
    };
    match database::run_migrations(pool).await {
        Ok(()) => {
            tracing::info!("数据库迁移同步完成（MIGRATE_ONLY）");
            ExitCode::SUCCESS
        }
        Err(err) => {
            tracing::error!(error = %err, "数据库迁移失败（MIGRATE_ONLY）");
            ExitCode::from(1)
        }
    }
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

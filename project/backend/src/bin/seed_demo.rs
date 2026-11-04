//! 演示账号种子装载入口：仅在显式执行本 bin 时运行。
//!
//! 启动时自动装载见 `backend::seed::seed_demo`（`SEED_DEMO_ON_START` 开关）——
//! 两者共用同一份逻辑，本 bin 只是独立触发入口。

use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use backend::config::AppConfig;
use backend::infrastructure::password::Argon2PasswordHasher;
use backend::seed::{SeedSummary, seed_demo};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(summary) => {
            print_summary(&summary);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("演示数据装载失败：{err:#}");
            ExitCode::from(1)
        }
    }
}

async fn run() -> Result<SeedSummary> {
    let config = AppConfig::from_env().context("加载后端配置失败（请确认 DATABASE_URL）")?;
    let pool = connect(&config).await?;
    let hasher = Argon2PasswordHasher::from_config(&config);
    seed_demo(&pool, &hasher).await
}

fn print_summary(summary: &SeedSummary) {
    println!(
        "演示数据装载完成：学校={}({})，角色=student/service_admin/knowledge_admin，\
         学期=2026-2027学年第一学期，课程={} 门，报修分类={} 个，演示工单={}，初始口令=Demo@2026",
        summary.school_name,
        summary.school_code,
        summary.courses,
        summary.categories,
        summary.ticket_no,
    );
}

async fn connect(config: &AppConfig) -> Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(config.database_connect_timeout_seconds))
        .connect(&config.database_url)
        .await
        .context("连接数据库失败（请确认 DATABASE_URL 与数据库可达）")
}

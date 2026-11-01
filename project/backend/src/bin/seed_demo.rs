//! 演示账号种子装载入口：仅在显式执行本 bin 时运行，不随服务启动触发。

use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use backend::config::AppConfig;
use backend::domain::ports::PasswordHasher;
use backend::infrastructure::password::Argon2PasswordHasher;

const DEMO_SCHOOL_NAME: &str = "演示大学";
const DEMO_SCHOOL_CODE: &str = "DEMO";
const DEMO_CAMPUS_NAME: &str = "主校区";
const DEMO_CAMPUS_CODE: &str = "MAIN";
const DEMO_STUDENT_NO: &str = "2024DEMO001";
const DEMO_PASSWORD: &str = "Demo@2026";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("演示数据装载失败：{err:#}");
            ExitCode::from(1)
        }
    }
}

async fn run() -> Result<()> {
    let config = AppConfig::from_env().context("加载后端配置失败（请确认 DATABASE_URL）")?;
    let pool = connect(&config).await?;
    let hasher = Argon2PasswordHasher::from_config(&config);

    let mut tx = pool.begin().await.context("开启数据库事务失败")?;

    let school_id: Uuid = sqlx::query_scalar(
        "INSERT INTO schools (name, code) VALUES ($1, $2)
         ON CONFLICT (code) DO UPDATE SET name = EXCLUDED.name, updated_at = now()
         RETURNING id",
    )
    .bind(DEMO_SCHOOL_NAME)
    .bind(DEMO_SCHOOL_CODE)
    .fetch_one(&mut *tx)
    .await
    .context("写入演示学校失败")?;

    sqlx::query(
        "INSERT INTO campuses (school_id, name, code) VALUES ($1, $2, $3)
         ON CONFLICT (school_id, code) DO UPDATE SET name = EXCLUDED.name, updated_at = now()",
    )
    .bind(school_id)
    .bind(DEMO_CAMPUS_NAME)
    .bind(DEMO_CAMPUS_CODE)
    .execute(&mut *tx)
    .await
    .context("写入演示校区失败")?;

    let student_id = upsert_account(&mut tx, &hasher, "demo_student").await?;
    let service_admin_id = upsert_account(&mut tx, &hasher, "demo_service_admin").await?;
    let knowledge_admin_id = upsert_account(&mut tx, &hasher, "demo_knowledge_admin").await?;

    assign_role(&mut tx, student_id, "student", "self").await?;
    assign_role(&mut tx, service_admin_id, "service_admin", "global").await?;
    assign_role(&mut tx, knowledge_admin_id, "knowledge_admin", "global").await?;

    sqlx::query(
        "INSERT INTO student_profiles (user_id, student_no, school_id) VALUES ($1, $2, $3)
         ON CONFLICT (user_id) DO UPDATE
         SET student_no = EXCLUDED.student_no, school_id = EXCLUDED.school_id, updated_at = now()",
    )
    .bind(student_id)
    .bind(DEMO_STUDENT_NO)
    .bind(school_id)
    .execute(&mut *tx)
    .await
    .context("写入演示学生资料失败")?;

    tx.commit().await.context("提交数据库事务失败")?;

    println!(
        "演示数据装载完成：学校={DEMO_SCHOOL_NAME}({DEMO_SCHOOL_CODE})，角色=student/service_admin/knowledge_admin，初始口令={DEMO_PASSWORD}"
    );
    Ok(())
}

async fn connect(config: &AppConfig) -> Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(config.database_connect_timeout_seconds))
        .connect(&config.database_url)
        .await
        .context("连接数据库失败（请确认 DATABASE_URL 与数据库可达）")
}

async fn upsert_account(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    hasher: &Argon2PasswordHasher,
    username: &str,
) -> Result<Uuid> {
    let password_hash = hasher
        .hash(DEMO_PASSWORD)
        .map_err(|err| anyhow::anyhow!("生成演示口令哈希失败：{err:?}"))?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, status) VALUES ($1, $2, 'active')
         ON CONFLICT (username) DO UPDATE
         SET password_hash = EXCLUDED.password_hash, status = 'active', updated_at = now()
         RETURNING id",
    )
    .bind(username)
    .bind(password_hash)
    .fetch_one(&mut **tx)
    .await
    .with_context(|| format!("写入演示账号 {username} 失败"))?;

    Ok(id)
}

async fn assign_role(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    role: &str,
    scope_type: &str,
) -> Result<()> {
    sqlx::query("DELETE FROM user_roles WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("重置演示账号既有角色失败（user_id={user_id}）"))?;

    sqlx::query(
        "INSERT INTO user_roles (user_id, role, scope_type, scope_id) VALUES ($1, $2, $3, NULL)",
    )
    .bind(user_id)
    .bind(role)
    .bind(scope_type)
    .execute(&mut **tx)
    .await
    .with_context(|| format!("写入演示账号角色 {role} 失败"))?;

    Ok(())
}

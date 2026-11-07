//! 演示初始数据种子：演示学校/校区、三角色账号、全局字典。
//!
//! 两种触发方式（逻辑同一份，不复制）：
//! 1. **启动时自动装载**：`SEED_DEMO_ON_START` 开关（默认 `APP_ENV != "production"` 即开启）；
//! 2. **手动执行**：`cargo run --bin seed_demo`。
//!
//! 约束：
//! - 种子**不经过** `migrations/*.sql`，仅经本模块或独立 bin 装载；
//! - 全部写入幂等（可重复执行），单事务提交（失败整体回滚）；
//! - 并发启动经咨询锁串行化。

use anyhow::{Context, Result};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::PasswordHasher;
use crate::infrastructure::password::Argon2PasswordHasher;

/// 种子事务咨询锁键（`pg_advisory_xact_lock`，随事务释放）。
const SEED_LOCK_KEY: &str = "campuslife_seed_demo";

const DEMO_SCHOOL_NAME: &str = "科文学院";
const DEMO_SCHOOL_CODE: &str = "KWXY";
const DEMO_CAMPUS_NAME: &str = "主校区";
const DEMO_CAMPUS_CODE: &str = "MAIN";
const DEMO_STUDENT_NO: &str = "2024DEMO001";
const DEMO_PASSWORD: &str = "abc123456";

/// 装载结果摘要（由调用方决定打印还是记日志）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedSummary {
    pub school_name: String,
    pub school_code: String,
}

/// 装载演示初始数据（幂等；单事务；并发时经咨询锁串行化）。
pub async fn seed_demo(pool: &PgPool, hasher: &Argon2PasswordHasher) -> Result<SeedSummary> {
    let mut tx = pool.begin().await.context("开启数据库事务失败")?;

    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
        .bind(SEED_LOCK_KEY)
        .execute(&mut *tx)
        .await
        .context("获取种子咨询锁失败")?;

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

    let student_id = upsert_account(&mut tx, hasher, "student").await?;
    let teacher_id = upsert_account(&mut tx, hasher, "teacher").await?;
    let admin_id = upsert_account(&mut tx, hasher, "admin").await?;

    assign_role(&mut tx, student_id, "student", "self").await?;
    assign_role(&mut tx, teacher_id, "teacher", "global").await?;
    assign_role(&mut tx, admin_id, "admin", "global").await?;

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

    seed_dictionary(&mut tx).await?;

    tx.commit().await.context("提交数据库事务失败")?;

    Ok(SeedSummary {
        school_name: DEMO_SCHOOL_NAME.to_string(),
        school_code: DEMO_SCHOOL_CODE.to_string(),
    })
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

/// 全局字典种子：(分类 code, 分类 name, 项列表[(value, label, sort_order)])
const DEMO_DICTIONARIES: &[(&str, &str, &[(&str, &str, i32)])] = &[
    (
        "regulation_category",
        "规章分类",
        &[
            ("student_status", "学籍管理", 1),
            ("exam", "考试管理", 2),
            ("scholarship", "奖学金", 3),
            ("dorm", "宿舍管理", 4),
            ("leave", "请假休学", 5),
            ("graduation", "毕业学位", 6),
            ("other", "其他", 7),
        ],
    ),
    (
        "urgency_level",
        "紧急程度",
        &[
            ("urgent", "紧急", 1),
            ("normal", "普通", 2),
            ("low", "低", 3),
        ],
    ),
    (
        "notification_type",
        "通知类型",
        &[
            ("announcement", "公告", 1),
            ("system", "系统", 2),
        ],
    ),
    (
        "agent_tool_type",
        "Agent 工具类型",
        &[
            ("readonly", "只读", 1),
            ("write", "写入", 2),
        ],
    ),
];

/// 全局字典种子：分类与项均按 code/value 判重插入（幂等）。
async fn seed_dictionary(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<()> {
    for (cat_code, cat_name, items) in DEMO_DICTIONARIES {
        sqlx::query(
            "INSERT INTO dict_categories (code, name, is_system, sort_order)
             VALUES ($1, $2, true, 0)
             ON CONFLICT (code) DO UPDATE SET name = EXCLUDED.name, updated_at = now()",
        )
        .bind(cat_code)
        .bind(cat_name)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("写入字典分类 {cat_code} 失败"))?;

        for (value, label, sort_order) in *items {
            sqlx::query(
                "INSERT INTO dict_items (category_code, value, label, sort_order)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (category_code, value) DO UPDATE
                 SET label = EXCLUDED.label, sort_order = EXCLUDED.sort_order, updated_at = now()",
            )
            .bind(cat_code)
            .bind(value)
            .bind(label)
            .bind(sort_order)
            .execute(&mut **tx)
            .await
            .with_context(|| format!("写入字典项 {cat_code}.{value} 失败"))?;
        }
    }
    Ok(())
}

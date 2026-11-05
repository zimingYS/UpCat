//! 演示初始数据种子：演示学校/校区、四角色账号、课表与报修演示数据、全局字典。
//!
//! 两种触发方式（逻辑同一份，不复制）：
//! 1. **启动时自动装载**：`SEED_DEMO_ON_START` 开关（默认 `APP_ENV != "production"` 即开启）；
//! 2. **手动执行**：`cargo run --bin seed_demo`。
//!
//! 约束（与《数据库设计》§11 一致）：
//! - 种子**不经过** `migrations/*.sql`，仅经本模块或独立 bin 装载；
//! - 全部写入幂等（可重复执行），单事务提交（失败整体回滚，不残留部分数据）；
//! - 并发启动经咨询锁串行化，避免 DELETE+INSERT 互相踩踏。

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
const DEMO_SEMESTER_NAME: &str = "2026-2027学年第一学期";
const DEMO_TICKET_NO: &str = "REP-20261104-D001";

/// 节次时间配置（D06：节次时间必须来自配置表，禁止代码写死——此处即种子写入配置表的数据源）。
const SECTION_TIMES: &[(i32, &str, &str)] = &[
    (1, "08:00", "08:45"),
    (2, "08:55", "09:40"),
    (3, "10:00", "10:45"),
    (4, "10:55", "11:40"),
    (5, "14:00", "14:45"),
    (6, "14:55", "15:40"),
    (7, "16:00", "16:45"),
    (8, "16:55", "17:40"),
    (9, "19:00", "19:45"),
    (10, "19:55", "20:40"),
    (11, "20:50", "21:35"),
    (12, "21:45", "22:30"),
];

/// 演示课程（course_name, weekday 1-7, start_section, end_section, week_type, start_week, end_week, teacher, classroom, course_code）。
const DEMO_COURSES: &[(&str, i16, i32, i32, &str, i32, i32, &str, &str, &str)] = &[
    (
        "高等数学（二）",
        1,
        1,
        2,
        "every",
        1,
        18,
        "王振国",
        "教三-101",
        "MATH2011",
    ),
    (
        "大学英语（三）",
        1,
        3,
        4,
        "every",
        1,
        18,
        "Lisa Chen",
        "外语楼-302",
        "ENGL2011",
    ),
    (
        "数据结构与算法",
        2,
        1,
        2,
        "every",
        1,
        18,
        "李明",
        "信息楼-205",
        "CS2103",
    ),
    (
        "程序设计综合实践",
        2,
        5,
        6,
        "every",
        9,
        18,
        "李明",
        "机房-301",
        "CS2104",
    ),
    (
        "计算机组成原理",
        3,
        1,
        2,
        "every",
        1,
        18,
        "赵岩",
        "信息楼-208",
        "CS2201",
    ),
    (
        "线性代数",
        3,
        5,
        6,
        "odd",
        1,
        18,
        "王振国",
        "教三-105",
        "MATH2013",
    ),
    (
        "马克思主义基本原理",
        4,
        1,
        2,
        "every",
        1,
        16,
        "刘倩",
        "文科楼-401",
        "MARX1001",
    ),
    (
        "概率论与数理统计",
        4,
        3,
        4,
        "even",
        1,
        18,
        "陈晓",
        "教三-102",
        "MATH2015",
    ),
    (
        "大学物理实验",
        5,
        7,
        8,
        "every",
        5,
        16,
        "孙鹏",
        "实验楼-B12",
        "PHYS1102",
    ),
    (
        "体育（篮球）",
        5,
        9,
        10,
        "every",
        1,
        16,
        "高翔",
        "体育馆",
        "PE1003",
    ),
];

/// 演示报修分类（name, code, sort_order）。
const DEMO_REPAIR_CATEGORIES: &[(&str, &str, i32)] = &[
    ("水电维修", "WATER_ELECTRIC", 1),
    ("门窗家具", "DOOR_WINDOW", 2),
    ("网络设备", "NETWORK", 3),
    ("空调暖通", "HVAC", 4),
    ("公共设施", "PUBLIC_FACILITY", 5),
];

/// 装载结果摘要（由调用方决定打印还是记日志）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedSummary {
    pub school_name: String,
    pub school_code: String,
    pub courses: usize,
    pub categories: usize,
    pub ticket_no: String,
}

/// 装载演示初始数据（幂等；单事务；并发时经咨询锁串行化）。
pub async fn seed_demo(pool: &PgPool, hasher: &Argon2PasswordHasher) -> Result<SeedSummary> {
    let mut tx = pool.begin().await.context("开启数据库事务失败")?;

    // 串行化并发种子：多实例同时启动时，避免 DELETE+INSERT 互相踩踏。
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

    let student_id = upsert_account(&mut tx, hasher, "demostudent").await?;
    let service_admin_id = upsert_account(&mut tx, hasher, "demoserviceadmin").await?;
    let knowledge_admin_id = upsert_account(&mut tx, hasher, "demoknowledgeadmin").await?;
    let system_admin_id = upsert_account(&mut tx, hasher, "demosystemadmin").await?;

    assign_role(&mut tx, student_id, "student", "self").await?;
    assign_role(&mut tx, service_admin_id, "service_admin", "global").await?;
    assign_role(&mut tx, knowledge_admin_id, "knowledge_admin", "global").await?;
    assign_role(&mut tx, system_admin_id, "system_admin", "global").await?;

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

    // ---- 课表演示数据：学期 + 节次配置 + 课程安排 ----
    let semester_id = upsert_semester(&mut tx, school_id).await?;
    reset_section_times(&mut tx, semester_id).await?;
    reset_courses(&mut tx, semester_id, student_id).await?;

    // ---- 报修演示数据：分类 + 一条学生提交的工单（含创建事件）----
    seed_repair_categories(&mut tx, school_id).await?;
    seed_demo_ticket(&mut tx, school_id, student_id).await?;

    // ---- 全局字典种子（规章分类、优先级、通知类型等）----
    seed_dictionary(&mut tx).await?;

    tx.commit().await.context("提交数据库事务失败")?;

    Ok(SeedSummary {
        school_name: DEMO_SCHOOL_NAME.to_string(),
        school_code: DEMO_SCHOOL_CODE.to_string(),
        courses: DEMO_COURSES.len(),
        categories: DEMO_REPAIR_CATEGORIES.len(),
        ticket_no: DEMO_TICKET_NO.to_string(),
    })
}

/// 演示学期：不存在则插入（覆盖当天，教学周第 10 周）；已存在则复用。
async fn upsert_semester(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    school_id: Uuid,
) -> Result<Uuid> {
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO semesters (school_id, name, start_date, end_date, teaching_week_config)
         SELECT $1, $2, DATE '2026-08-31', DATE '2027-01-17', '{\"total_weeks\": 20}'::jsonb
         WHERE NOT EXISTS (SELECT 1 FROM semesters WHERE school_id = $1 AND name = $2)
         RETURNING id",
    )
    .bind(school_id)
    .bind(DEMO_SEMESTER_NAME)
    .fetch_optional(&mut **tx)
    .await
    .context("写入演示学期失败")?;

    if let Some(id) = inserted {
        return Ok(id);
    }

    sqlx::query_scalar("SELECT id FROM semesters WHERE school_id = $1 AND name = $2")
        .bind(school_id)
        .bind(DEMO_SEMESTER_NAME)
        .fetch_one(&mut **tx)
        .await
        .context("读取演示学期失败")
}

/// 节次时间：先清后插（演示学期专属，全量重置保证可重复执行）。
async fn reset_section_times(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    semester_id: Uuid,
) -> Result<()> {
    sqlx::query("DELETE FROM section_times WHERE semester_id = $1")
        .bind(semester_id)
        .execute(&mut **tx)
        .await
        .context("清理演示节次配置失败")?;

    for (section_no, start_time, end_time) in SECTION_TIMES {
        sqlx::query(
            "INSERT INTO section_times (semester_id, section_no, start_time, end_time)
             VALUES ($1, $2, $3::time, $4::time)",
        )
        .bind(semester_id)
        .bind(section_no)
        .bind(start_time)
        .bind(end_time)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("写入第 {section_no} 节课次时间失败"))?;
    }
    Ok(())
}

/// 演示课程：先清后插（仅清理 demostudent 在演示学期下的课程）。
async fn reset_courses(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    semester_id: Uuid,
    student_id: Uuid,
) -> Result<()> {
    sqlx::query("DELETE FROM course_schedules WHERE student_id = $1 AND semester_id = $2")
        .bind(student_id)
        .bind(semester_id)
        .execute(&mut **tx)
        .await
        .context("清理演示课程失败")?;

    for (
        name,
        weekday,
        start_section,
        end_section,
        week_type,
        start_week,
        end_week,
        teacher,
        classroom,
        code,
    ) in DEMO_COURSES
    {
        sqlx::query(
            "INSERT INTO course_schedules
             (student_id, semester_id, course_name, course_code, teacher, weekday,
              start_section, end_section, start_week, end_week, week_type, classroom)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(student_id)
        .bind(semester_id)
        .bind(name)
        .bind(code)
        .bind(teacher)
        .bind(weekday)
        .bind(start_section)
        .bind(end_section)
        .bind(start_week)
        .bind(end_week)
        .bind(week_type)
        .bind(classroom)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("写入演示课程 {name} 失败"))?;
    }
    Ok(())
}

/// 报修分类：按（学校, 名称）判重插入（表无唯一约束，用 NOT EXISTS 保证幂等）。
async fn seed_repair_categories(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    school_id: Uuid,
) -> Result<()> {
    for (name, code, sort_order) in DEMO_REPAIR_CATEGORIES {
        sqlx::query(
            "INSERT INTO repair_categories (school_id, name, code, sort_order)
             SELECT $1, $2, $3, $4
             WHERE NOT EXISTS (
                 SELECT 1 FROM repair_categories WHERE school_id = $1 AND name = $2
             )",
        )
        .bind(school_id)
        .bind(name)
        .bind(code)
        .bind(sort_order)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("写入报修分类 {name} 失败"))?;
    }
    Ok(())
}

/// 演示工单：demostudent 提交的一条"待受理"工单 + 创建事件（按工单号判重，幂等）。
async fn seed_demo_ticket(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    school_id: Uuid,
    student_id: Uuid,
) -> Result<()> {
    let ticket_id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO repair_tickets
         (ticket_no, school_id, creator_id, category_id, building, room, location_detail,
          description, status, client_request_id)
         SELECT $1, $2, $3, c.id, '5号宿舍楼', '302', '卫生间',
               '卫生间水龙头漏水，水流较大，需要尽快维修。', 'submitted', 'seed-demo-ticket-001'
         FROM repair_categories c
         WHERE c.school_id = $2 AND c.name = '水电维修'
           AND NOT EXISTS (SELECT 1 FROM repair_tickets WHERE ticket_no = $1)
         RETURNING id",
    )
    .bind(DEMO_TICKET_NO)
    .bind(school_id)
    .bind(student_id)
    .fetch_optional(&mut **tx)
    .await
    .context("写入演示工单失败")?;

    if let Some(ticket_id) = ticket_id {
        sqlx::query(
            "INSERT INTO repair_ticket_events (ticket_id, operator_id, old_status, new_status, remark)
             VALUES ($1, $2, NULL, 'submitted', '提交报修工单')",
        )
        .bind(ticket_id)
        .bind(student_id)
        .execute(&mut **tx)
        .await
        .context("写入演示工单创建事件失败")?;
    }
    Ok(())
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
            ("repair", "报修", 1),
            ("workflow", "办事", 2),
            ("announcement", "公告", 3),
            ("schedule", "课表", 4),
            ("system", "系统", 5),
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

//! 首页聚合 API HTTP 集成测试。
//!
//! - **无库降级**用例（`test_state()` 指向本机未监听端口）覆盖 401 / 前置 400 / 503 / fallback 404 / 回归。
//!   说明：无数据库时**无法完成鉴权**，故"真实聚合""本人隔离""部分降级""越权口径"**不能**在无库场景断言，
//!   必须在真实库场景验证（下方 `#[ignore]`），**不得伪报为无库通过**。
//! - **真实库**用例合并为单个 `#[ignore]`（避免并发用例互相干扰"当前学期"判定），需 `DATABASE_URL`：
//!   `DATABASE_URL=postgres://... cargo test --locked --test dashboard_api -- --ignored`

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::domain::ports::PasswordHasher;
use backend::infrastructure::password::Argon2PasswordHasher;
use backend::state::AppState;
use chrono::{Datelike, Duration, NaiveTime, Utc};
use serde_json::Value;
use uuid::Uuid;

fn test_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        _ => None,
    })
    .expect("test config should load");
    AppState::new(config)
}

async fn spawn_server_with(state: AppState) -> String {
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind ephemeral port");
    let address = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve test app");
    });
    format!("http://{address}/api/v1")
}

async fn spawn_server() -> String {
    spawn_server_with(test_state()).await
}

#[tokio::test]
async fn dashboard_requires_authentication() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/me/dashboard"))
        .send()
        .await
        .expect("request without token");

    assert_eq!(response.status(), 401);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "UNAUTHORIZED");
    assert!(body["request_id"].as_str().unwrap().starts_with("req_"));
}

#[tokio::test]
async fn invalid_date_returns_400_before_auth() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    for path in ["/me/dashboard?date=2026-13-99", "/me/dashboard?date=abc"] {
        let response = client
            .get(format!("{base}{path}"))
            .send()
            .await
            .expect("request invalid date");
        // 查询参数校验先于鉴权：非法输入即使未登录也返回 400。
        assert_eq!(response.status(), 400, "{path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["error_code"], "VALIDATION_ERROR", "{path}");
        assert_eq!(body["details"]["field"], "date", "{path}");
    }
}

#[tokio::test]
async fn database_unavailable_returns_503() {
    let base = spawn_server().await;
    // 形态合法的令牌（64 位十六进制）使鉴权进入数据库访问阶段。
    let token = "a".repeat(64);
    let response = reqwest::Client::new()
        .get(format!("{base}/me/dashboard"))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("request with token but no database");

    assert_eq!(response.status(), 503);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["error_code"], "SERVICE_UNAVAILABLE");
    assert!(body["request_id"].is_string());
}

#[tokio::test]
async fn unregistered_method_returns_404() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    for request in [
        client.post(format!("{base}/me/dashboard")),
        client.patch(format!("{base}/me/dashboard")),
    ] {
        let response = request.send().await.expect("request unsupported method");
        assert_eq!(response.status(), 404);
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["error_code"], "NOT_FOUND");
    }
}

#[tokio::test]
async fn existing_endpoints_are_not_regressed() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();

    let health = client
        .get(format!("{base}/health"))
        .send()
        .await
        .expect("request health");
    assert_eq!(health.status(), 200);

    let me = client
        .get(format!("{base}/me"))
        .send()
        .await
        .expect("request me");
    assert_eq!(me.status(), 401);

    let today = client
        .get(format!("{base}/schedule/today"))
        .send()
        .await
        .expect("request schedule today");
    assert_eq!(today.status(), 401);

    let patch_me = client
        .patch(format!("{base}/me"))
        .send()
        .await
        .expect("request patch me");
    assert_eq!(patch_me.status(), 404);
}

// ---------------------------------------------------------------------------
// 真实数据库端到端（单用例，覆盖 DASH-01…DASH-08）
// ---------------------------------------------------------------------------

fn real_config() -> AppConfig {
    let url = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .expect("DATABASE_URL must be set to run ignored real-database tests");
    AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some(url.clone()),
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        _ => None,
    })
    .expect("real config")
}

async fn real_pool(config: &AppConfig) -> sqlx::PgPool {
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("connect real database");
    backend::infrastructure::database::run_migrations(&pool)
        .await
        .expect("run migrations");
    purge(&pool).await;
    pool
}

async fn purge(pool: &sqlx::PgPool) {
    let statements = [
        "DELETE FROM repair_ticket_events WHERE ticket_id IN \
         (SELECT id FROM repair_tickets WHERE creator_id IN \
          (SELECT id FROM users WHERE username LIKE 'dash_test_%'))",
        "DELETE FROM repair_tickets WHERE creator_id IN \
         (SELECT id FROM users WHERE username LIKE 'dash_test_%')",
        "DELETE FROM repair_categories WHERE school_id IN \
         (SELECT id FROM schools WHERE code LIKE 'dash-test-%')",
        "DELETE FROM section_times WHERE semester_id IN \
         (SELECT id FROM semesters WHERE school_id IN \
          (SELECT id FROM schools WHERE code LIKE 'dash-test-%'))",
        "DELETE FROM course_schedules WHERE student_id IN \
         (SELECT id FROM users WHERE username LIKE 'dash_test_%')",
        "DELETE FROM semesters WHERE school_id IN \
         (SELECT id FROM schools WHERE code LIKE 'dash-test-%')",
        "DELETE FROM user_roles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'dash_test_%')",
        "DELETE FROM student_profiles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'dash_test_%')",
        "DELETE FROM users WHERE username LIKE 'dash_test_%'",
        "DELETE FROM schools WHERE code LIKE 'dash-test-%'",
    ];
    for statement in statements {
        let _ = sqlx::query(statement).execute(pool).await;
    }
}

struct Fixture {
    student: String,
    student_without_profile: String,
    admin: String,
    school_name: String,
    other_ticket_count: usize,
}

async fn seed(pool: &sqlx::PgPool, config: &AppConfig) -> Fixture {
    let password = "dash-test-password";
    let hash = Argon2PasswordHasher::from_config(config)
        .hash(password)
        .expect("hash demo password");

    let school_id = Uuid::new_v4();
    let school_name = "仪表盘测试学校".to_string();
    sqlx::query("INSERT INTO schools (id, name, code) VALUES ($1, $2, $3)")
        .bind(school_id)
        .bind(&school_name)
        .bind(format!("dash-test-{}", Uuid::new_v4().simple()))
        .execute(pool)
        .await
        .expect("insert school");

    let today = (Utc::now() + Duration::hours(8)).date_naive();
    let semester_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO semesters (id, school_id, name, start_date, end_date, teaching_week_config) \
         VALUES ($1, $2, '仪表盘测试学期', $3, $4, '{}'::jsonb)",
    )
    .bind(semester_id)
    .bind(school_id)
    .bind(today - Duration::days(56))
    .bind(today + Duration::days(56))
    .execute(pool)
    .await
    .expect("insert semester");

    for (no, sh, sm, eh, em) in [(1, 8, 0, 8, 45), (2, 8, 55, 9, 40)] {
        sqlx::query(
            "INSERT INTO section_times (id, semester_id, section_no, start_time, end_time) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(semester_id)
        .bind(no)
        .bind(NaiveTime::from_hms_opt(sh, sm, 0).expect("time"))
        .bind(NaiveTime::from_hms_opt(eh, em, 0).expect("time"))
        .execute(pool)
        .await
        .expect("insert section time");
    }

    let student = seed_account(pool, &hash, school_id, "student", true).await;
    let student_without_profile = seed_account(pool, &hash, school_id, "student", false).await;
    let admin = seed_account(pool, &hash, school_id, "admin", false).await;
    let other = seed_account(pool, &hash, school_id, "student", true).await;

    // 学校范围内一个可用分类，供工单引用。
    let category_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO repair_categories (id, school_id, name, code, enabled, sort_order) \
         VALUES ($1, $2, '仪表盘测试分类', 'DASH-TEST', true, 1)",
    )
    .bind(category_id)
    .bind(school_id)
    .execute(pool)
    .await
    .expect("insert category");

    // 本人今日课程（保证"今日课表"非空）。
    let weekday = today.weekday().num_days_from_monday() as i16 + 1;
    let student_id: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
        .bind(&student)
        .fetch_one(pool)
        .await
        .expect("student id");
    sqlx::query(
        "INSERT INTO course_schedules \
         (id, student_id, semester_id, course_name, teacher, weekday, start_section, end_section, \
          start_week, end_week, week_type, classroom) \
         VALUES ($1, $2, $3, '仪表盘测试课程', '测试教师', $4, 1, 2, 1, 40, 'every', 'A101')",
    )
    .bind(Uuid::new_v4())
    .bind(student_id)
    .bind(semester_id)
    .bind(weekday)
    .execute(pool)
    .await
    .expect("insert course");

    // 本人报修：submitted×2、processing×1、completed×1（completed 不应计入）。
    seed_ticket(pool, student_id, category_id, "submitted").await;
    seed_ticket(pool, student_id, category_id, "submitted").await;
    seed_ticket(pool, student_id, category_id, "processing").await;
    seed_ticket(pool, student_id, category_id, "completed").await;

    // 他人工单（同样 submitted），用于验证"本人隔离"。
    let other_id: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
        .bind(&other)
        .fetch_one(pool)
        .await
        .expect("other id");
    seed_ticket(pool, other_id, category_id, "submitted").await;

    Fixture {
        student,
        student_without_profile,
        admin,
        school_name,
        other_ticket_count: 1,
    }
}

async fn seed_account(
    pool: &sqlx::PgPool,
    hash: &str,
    school: Uuid,
    kind: &str,
    with_profile: bool,
) -> String {
    let user_id = Uuid::new_v4();
    let username = format!("dash_test_{}_{}", kind, Uuid::new_v4().simple());
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, status) VALUES ($1, $2, $3, 'active')",
    )
    .bind(user_id)
    .bind(&username)
    .bind(hash)
    .execute(pool)
    .await
    .expect("insert user");

    if kind == "student" {
        sqlx::query(
            "INSERT INTO user_roles (id, user_id, role, scope_type, scope_id) \
             VALUES ($1, $2, 'student', 'self', NULL)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .execute(pool)
        .await
        .expect("insert student role");
        if with_profile {
            sqlx::query(
                "INSERT INTO student_profiles (id, user_id, student_no, school_id) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(Uuid::new_v4())
            .bind(user_id)
            .bind(format!("S{}", Uuid::new_v4().simple()))
            .bind(school)
            .execute(pool)
            .await
            .expect("insert profile");
        }
    } else {
        sqlx::query(
            "INSERT INTO user_roles (id, user_id, role, scope_type, scope_id) \
             VALUES ($1, $2, 'service_admin', 'school', $3)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(school)
        .execute(pool)
        .await
        .expect("insert admin role");
    }
    username
}

async fn seed_ticket(pool: &sqlx::PgPool, creator_id: Uuid, category_id: Uuid, status: &str) {
    // school_id 取自创建者的学生资料（归属学校）。
    sqlx::query(
        "INSERT INTO repair_tickets \
         (ticket_no, school_id, creator_id, category_id, building, room, description, status) \
         SELECT $2, school_id, $1, $3, '测试楼', '101', '测试报修', $4 \
         FROM student_profiles WHERE user_id = $1",
    )
    .bind(creator_id)
    .bind(format!("DASH-{}-{}", status, Uuid::new_v4().simple()))
    .bind(category_id)
    .bind(status)
    .execute(pool)
    .await
    .expect("insert repair ticket");
}

async fn login(client: &reqwest::Client, base: &str, username: &str) -> String {
    let response = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": username, "password": "dash-test-password" }))
        .send()
        .await
        .expect("request login");
    assert_eq!(
        response.status(),
        200,
        "login should succeed for {username}"
    );
    let body: Value = response.json().await.expect("login json");
    body["data"]["access_token"]
        .as_str()
        .expect("access_token")
        .to_string()
}

async fn get_dashboard(client: &reqwest::Client, url: String, token: &str) -> (u16, Value) {
    let response = client
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("request dashboard");
    let status = response.status().as_u16();
    (status, response.json().await.expect("json body"))
}

#[tokio::test]
#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]
async fn dashboard_aggregation_with_real_database() {
    let config = real_config();
    let pool = real_pool(&config).await;
    let fixture = seed(&pool, &config).await;
    let base = spawn_server_with(AppState::new(config.clone())).await;
    let client = reqwest::Client::new();
    let token = login(&client, &base, &fixture.student).await;

    // DASH-01 / DASH-02 / DASH-03：真实聚合。
    let (status, body) = get_dashboard(&client, format!("{base}/me/dashboard"), &token).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["code"], 200);
    assert_eq!(body["data"]["profile"]["display_name"], fixture.student);
    assert_eq!(body["data"]["profile"]["school_name"], fixture.school_name);
    let courses = body["data"]["today_schedule"].as_array().unwrap();
    assert_eq!(courses.len(), 1, "今日应有本人 1 门课程");
    assert_eq!(courses[0]["course_name"], "仪表盘测试课程");
    assert_eq!(courses[0]["start_time"], "08:00");
    assert_eq!(courses[0]["end_time"], "09:40");
    assert!(matches!(
        courses[0]["week_type"].as_str().unwrap(),
        "every" | "odd" | "even"
    ));
    assert_eq!(body["data"]["repair_summary"]["submitted"], 2);
    assert_eq!(body["data"]["repair_summary"]["processing"], 1);
    assert_eq!(body["data"]["repair_summary"]["pending_confirmation"], 0);
    // DASH-04：未实现模块占位为零/空（显式断言）。
    assert_eq!(
        body["data"]["todo_summary"]["incomplete_checklist_items"],
        0
    );
    assert_eq!(body["data"]["unread_announcement_count"], 0);
    assert_eq!(
        body["data"]["recent_announcements"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    // DASH-06：伪造身份参数不生效（仍返回本人数据）。
    let (status, forged) = get_dashboard(
        &client,
        format!("{base}/me/dashboard?user_id={}", Uuid::new_v4()),
        &token,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(forged["data"]["repair_summary"]["submitted"], 2);

    // DASH-05：目标日期不在任何学期内 → 课表降级为空数组、整体仍 200。
    let outside = (Utc::now() + Duration::hours(8)).date_naive() + Duration::days(200);
    let (status, degraded) = get_dashboard(
        &client,
        format!("{base}/me/dashboard?date={outside}"),
        &token,
    )
    .await;
    assert_eq!(status, 200, "无学期应降级而非整体失败：{degraded}");
    assert_eq!(
        degraded["data"]["today_schedule"].as_array().unwrap().len(),
        0
    );
    // 降级只影响课表，报修汇总仍为真实值（未伪装空数据）。
    assert_eq!(degraded["data"]["repair_summary"]["submitted"], 2);

    // DASH-07：权限口径（D-D1 建议默认：管理员访问 → 403）。
    let admin_token = login(&client, &base, &fixture.admin).await;
    let (status, forbidden) =
        get_dashboard(&client, format!("{base}/me/dashboard"), &admin_token).await;
    assert_eq!(status, 403, "{forbidden}");
    assert_eq!(forbidden["error_code"], "FORBIDDEN");

    // DASH-08：无学生资料（无学校归属）→ school_name 为空值，其余仍 200。
    let no_profile_token = login(&client, &base, &fixture.student_without_profile).await;
    let (status, no_profile) =
        get_dashboard(&client, format!("{base}/me/dashboard"), &no_profile_token).await;
    assert_eq!(status, 200);
    assert!(no_profile["data"]["profile"]["school_name"].is_null());
    assert_eq!(no_profile["data"]["repair_summary"]["submitted"], 0);

    // 他人工单未计入本人汇总（隔离校验，combined with other_ticket_count 说明）。
    assert_eq!(fixture.other_ticket_count, 1);

    purge(&pool).await;
}

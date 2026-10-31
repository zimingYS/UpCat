//! 课表查询 API HTTP 集成测试。
//!
//! - 无库降级用例（`test_state()` 指向本机未监听端口）验证 401 / 400 / 503，**不代表真实数据库连通**。
//! - 真实数据库用例以 `#[ignore]` 标注，需 `DATABASE_URL` 指向运行中的 `campuslife-db`：
//!   `DATABASE_URL=postgres://campuslife:change_me@127.0.0.1:5432/campuslife \
//!    cargo test --locked --test schedule_api -- --ignored`
//!   用例会自行执行迁移、清理并写入临时演示数据，结束时再次清理。
//!
//! 说明：失败中断可能遗留演示数据，故每个真实库用例开始前先执行 `purge_fixtures` 自清理；
//! 因此本文件中真实库用例**合并为一个**，避免并发用例互相干扰"当前学期"判定。

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::domain::ports::PasswordHasher;
use backend::infrastructure::password::Argon2PasswordHasher;
use backend::state::AppState;
use chrono::{Duration, NaiveTime, Utc};
use serde_json::Value;
use uuid::Uuid;

fn test_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        // 指向本机未监听端口：连接失败 -> 数据库不可用。
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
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

const PATHS: [&str; 3] = ["/semesters/current", "/schedule/today", "/schedule/week"];

#[tokio::test]
async fn endpoints_require_authentication() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    for path in PATHS {
        let response = client
            .get(format!("{base}{path}"))
            .send()
            .await
            .expect("request without token");
        assert_eq!(response.status(), 401, "path={path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["code"], 401);
        assert_eq!(body["error_code"], "UNAUTHORIZED", "path={path}");
        assert!(body["request_id"].is_string());
    }
}

#[tokio::test]
async fn invalid_date_and_param_values_return_400() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();

    let cases = [
        "/schedule/today?date=2026-13-99",
        "/schedule/week?week_start=abc",
        "/schedule/week?semester_id=not-a-uuid",
        "/schedule/week?week_type=monthly",
        "/schedule/today?week_type=weekly",
    ];

    for path in cases {
        let response = client
            .get(format!("{base}{path}"))
            .send()
            .await
            .expect("request with invalid params");
        // 查询参数校验先于鉴权：非法输入即使未登录也返回 400。
        assert_eq!(response.status(), 400, "path={path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["code"], 400, "path={path}");
        assert_eq!(body["error_code"], "VALIDATION_ERROR", "path={path}");
        assert!(body["request_id"].is_string());
    }
}

#[tokio::test]
async fn valid_query_without_token_returns_401() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/schedule/week?week_type=odd"))
        .send()
        .await
        .expect("request valid query without token");

    assert_eq!(response.status(), 401);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn endpoints_return_503_when_database_unavailable() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    // 形态合法的令牌（64 位十六进制），使鉴权进入数据库访问阶段并要求降级为 503。
    let token = "a".repeat(64);

    for path in PATHS {
        let response = client
            .get(format!("{base}{path}"))
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .await
            .expect("request with token but no database");
        assert_eq!(response.status(), 503, "path={path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["code"], 503);
        assert_eq!(body["error_code"], "SERVICE_UNAVAILABLE", "path={path}");
        assert!(body["request_id"].is_string());
    }
}

#[tokio::test]
async fn existing_health_endpoint_still_works() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/health"))
        .send()
        .await
        .expect("request health");

    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 200);
}

// ---------------------------------------------------------------------------
// 真实数据库（campuslife-db）端到端用例：默认 ignored，需 DATABASE_URL 环境变量。
// ---------------------------------------------------------------------------

const USERNAME_PREFIX: &str = "schedule_test_";
const SCHOOL_CODE_PREFIX: &str = "schedule-test-";

fn real_config() -> AppConfig {
    let url = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .expect("DATABASE_URL must be set to run ignored real-database tests");
    AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some(url.clone()),
        // 课表用例登录不涉及验证码；关闭以保持既有流程不变。
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        _ => None,
    })
    .expect("real config")
}

/// 清除历史演示数据（含上次失败遗留），保证"当前学期"判定不受污染。
async fn purge_fixtures(pool: &sqlx::PgPool) {
    let statements = [
        "DELETE FROM course_schedules WHERE student_id IN \
         (SELECT id FROM users WHERE username LIKE 'schedule_test_%')",
        "DELETE FROM section_times WHERE semester_id IN \
         (SELECT id FROM semesters WHERE school_id IN \
          (SELECT id FROM schools WHERE code LIKE 'schedule-test-%'))",
        "DELETE FROM semesters WHERE school_id IN \
         (SELECT id FROM schools WHERE code LIKE 'schedule-test-%')",
        "DELETE FROM user_roles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'schedule_test_%')",
        "DELETE FROM users WHERE username LIKE 'schedule_test_%'",
        "DELETE FROM schools WHERE code LIKE 'schedule-test-%'",
    ];
    for statement in statements {
        let _ = sqlx::query(statement).execute(pool).await;
    }
}

async fn real_pool(config: &AppConfig) -> sqlx::PgPool {
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("connect real database");
    backend::infrastructure::database::run_migrations(&pool)
        .await
        .expect("run migrations 0001..0003");
    purge_fixtures(&pool).await;
    pool
}

struct Fixture {
    school_id: Uuid,
    user_id: Uuid,
    semester_ready: Uuid,
    semester_without_sections: Uuid,
    username: String,
    password: String,
}

/// 写入临时演示数据：一个学期含完整节次配置（周一至周日各一门每周课程），
/// 另一个学期**不含**节次配置（验证"未配置节次"错误语义）。
async fn seed_fixture(pool: &sqlx::PgPool, config: &AppConfig) -> Fixture {
    let school_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let semester_ready = Uuid::new_v4();
    let semester_without_sections = Uuid::new_v4();
    let username = format!("{USERNAME_PREFIX}{}", Uuid::new_v4().simple());
    let password = "schedule-test-password".to_string();
    let password_hash = Argon2PasswordHasher::from_config(config)
        .hash(&password)
        .expect("hash demo password");

    let today = (Utc::now() + Duration::hours(8)).date_naive();
    let start_date = today - Duration::days(56);
    let end_date = today + Duration::days(56);

    sqlx::query("INSERT INTO schools (id, name, code) VALUES ($1, $2, $3)")
        .bind(school_id)
        .bind("schedule test school")
        .bind(format!("{SCHOOL_CODE_PREFIX}{}", Uuid::new_v4().simple()))
        .execute(pool)
        .await
        .expect("insert school");

    sqlx::query(
        "INSERT INTO users (id, username, password_hash, status) VALUES ($1, $2, $3, 'active')",
    )
    .bind(user_id)
    .bind(&username)
    .bind(&password_hash)
    .execute(pool)
    .await
    .expect("insert user");

    sqlx::query(
        "INSERT INTO user_roles (id, user_id, role, scope_type, scope_id) \
         VALUES ($1, $2, 'student', 'self', NULL)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .execute(pool)
    .await
    .expect("insert role");

    for semester_id in [semester_ready, semester_without_sections] {
        sqlx::query(
            "INSERT INTO semesters (id, school_id, name, start_date, end_date, teaching_week_config) \
             VALUES ($1, $2, $3, $4, $5, '{}'::jsonb)",
        )
        .bind(semester_id)
        .bind(school_id)
        .bind("schedule test semester")
        .bind(start_date)
        .bind(end_date)
        .execute(pool)
        .await
        .expect("insert semester");
    }

    // 仅 semester_ready 配置节次 1..4。
    let section_times = [
        (1, 8, 0, 8, 45),
        (2, 8, 55, 9, 40),
        (3, 10, 0, 10, 45),
        (4, 10, 55, 11, 40),
    ];
    for (section_no, sh, sm, eh, em) in section_times {
        sqlx::query(
            "INSERT INTO section_times (id, semester_id, section_no, start_time, end_time) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(semester_ready)
        .bind(section_no)
        .bind(NaiveTime::from_hms_opt(sh, sm, 0).expect("time"))
        .bind(NaiveTime::from_hms_opt(eh, em, 0).expect("time"))
        .execute(pool)
        .await
        .expect("insert section time");
    }

    // 覆盖周一至周日的每周课程（保证"今日"必有课）。
    for weekday in 1..=7i16 {
        sqlx::query(
            "INSERT INTO course_schedules \
             (id, student_id, semester_id, course_name, teacher, weekday, start_section, end_section, \
              start_week, end_week, week_type, classroom) \
             VALUES ($1, $2, $3, $4, $5, $6, 1, 2, 1, 40, 'every', $7)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(semester_ready)
        .bind(format!("test-course-{weekday}"))
        .bind("test teacher")
        .bind(weekday)
        .bind("test classroom A101")
        .execute(pool)
        .await
        .expect("insert course schedule");
    }

    // 无节次配置的学期：放一门生效课程，用于触发"未配置节次"。
    sqlx::query(
        "INSERT INTO course_schedules \
         (id, student_id, semester_id, course_name, teacher, weekday, start_section, end_section, \
          start_week, end_week, week_type, classroom) \
         VALUES ($1, $2, $3, $4, $5, 1, 1, 2, 1, 40, 'every', $6)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(semester_without_sections)
    .bind("test-course-no-sections")
    .bind("test teacher")
    .bind("test classroom B202")
    .execute(pool)
    .await
    .expect("insert course without sections");

    Fixture {
        school_id,
        user_id,
        semester_ready,
        semester_without_sections,
        username,
        password,
    }
}

async fn cleanup(pool: &sqlx::PgPool, fixture: &Fixture) {
    let _ = sqlx::query("DELETE FROM course_schedules WHERE student_id = $1")
        .bind(fixture.user_id)
        .execute(pool)
        .await;
    let _ = sqlx::query("DELETE FROM section_times WHERE semester_id = $1 OR semester_id = $2")
        .bind(fixture.semester_ready)
        .bind(fixture.semester_without_sections)
        .execute(pool)
        .await;
    let _ = sqlx::query("DELETE FROM semesters WHERE id = $1 OR id = $2")
        .bind(fixture.semester_ready)
        .bind(fixture.semester_without_sections)
        .execute(pool)
        .await;
    let _ = sqlx::query("DELETE FROM user_roles WHERE user_id = $1")
        .bind(fixture.user_id)
        .execute(pool)
        .await;
    let _ = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(fixture.user_id)
        .execute(pool)
        .await;
    let _ = sqlx::query("DELETE FROM schools WHERE id = $1")
        .bind(fixture.school_id)
        .execute(pool)
        .await;
}

async fn login(client: &reqwest::Client, base: &str, fixture: &Fixture) -> String {
    let response = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": fixture.username, "password": fixture.password }))
        .send()
        .await
        .expect("request login");
    assert_eq!(
        response.status(),
        200,
        "login should succeed with seeded account"
    );
    let body: Value = response.json().await.expect("login json");
    body["data"]["access_token"]
        .as_str()
        .expect("access_token")
        .to_string()
}

#[tokio::test]
#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]
async fn schedule_contract_isolation_and_section_errors_with_real_database() {
    let config = real_config();
    let pool = real_pool(&config).await;
    let fixture = seed_fixture(&pool, &config).await;
    let base = spawn_server_with(AppState::new(config.clone())).await;
    let client = reqwest::Client::new();
    let token = login(&client, &base, &fixture).await;
    let auth = format!("Bearer {token}");

    // 1) /semesters/current：含 semester 与教学周配置。
    let current: Value = client
        .get(format!("{base}/semesters/current"))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request current semester")
        .json()
        .await
        .expect("current json");
    assert_eq!(current["code"], 200);
    assert!(current["data"]["semester"]["id"].is_string());
    assert!(current["data"]["semester"]["name"].is_string());
    for field in ["current_week", "total_weeks", "start_date", "end_date"] {
        assert!(
            !current["data"]["teaching_week_config"][field].is_null(),
            "teaching_week_config.{field} 缺失"
        );
    }

    // 2) /schedule/week：周次 + 7 门课程，逐字段契约（含由节次配置推导的时间）。
    let week: Value = client
        .get(format!("{base}/schedule/week"))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request week")
        .json()
        .await
        .expect("week json");
    assert_eq!(week["code"], 200);
    assert!(week["data"]["semester"]["id"].is_string());
    assert!(week["data"]["week_start"].is_string());
    assert!(week["data"]["teaching_week"].is_u64());
    let courses = week["data"]["courses"].as_array().expect("courses array");
    assert_eq!(courses.len(), 7, "应返回本人该周 7 门课程");
    for course in courses {
        assert!(course["id"].is_string());
        assert!(course["course_name"].is_string());
        assert!(course["weekday"].is_number());
        assert!(course["start_section"].is_number());
        assert!(course["end_section"].is_number());
        assert!(course["start_time"].is_string());
        assert!(course["end_time"].is_string());
        assert!(course["classroom"].is_string());
        assert!(course["teacher"].is_string());
        assert!(matches!(
            course["week_type"].as_str().expect("week_type"),
            "every" | "odd" | "even"
        ));
    }

    // 3) week_type 过滤：全部为 every -> odd 过滤结果为空、every 过滤结果仍为 7。
    let odd: Value = client
        .get(format!("{base}/schedule/week?week_type=odd"))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request week odd")
        .json()
        .await
        .expect("week odd json");
    assert_eq!(odd["data"]["courses"].as_array().unwrap().len(), 0);
    let every: Value = client
        .get(format!("{base}/schedule/week?week_type=every"))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request week every")
        .json()
        .await
        .expect("week every json");
    assert_eq!(every["data"]["courses"].as_array().unwrap().len(), 7);

    // 4) /schedule/today：今日必有课（周一至周日全覆盖）。
    let today: Value = client
        .get(format!("{base}/schedule/today"))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request today")
        .json()
        .await
        .expect("today json");
    assert_eq!(today["code"], 200);
    assert!(!today["data"]["courses"].as_array().unwrap().is_empty());

    // 5) 身份隔离：伪造 student_id 查询参数不生效，仍按令牌用户过滤。
    let forged: Value = client
        .get(format!(
            "{base}/schedule/week?student_id={}",
            Uuid::new_v4()
        ))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request week with forged student_id")
        .json()
        .await
        .expect("forged json");
    assert_eq!(forged["data"]["courses"].as_array().unwrap().len(), 7);

    // 6) 未配置节次的学期：返回可理解的业务错误（422），非 500、非 panic。
    let missing = client
        .get(format!(
            "{base}/schedule/week?semester_id={}",
            fixture.semester_without_sections
        ))
        .header("Authorization", &auth)
        .send()
        .await
        .expect("request week without sections");
    assert_eq!(missing.status(), 422);
    let missing_body: Value = missing.json().await.expect("missing json");
    assert_eq!(missing_body["code"], 422);
    assert_eq!(
        missing_body["error_code"],
        "SCHEDULE_SECTION_TIME_NOT_CONFIGURED"
    );

    cleanup(&pool, &fixture).await;
}

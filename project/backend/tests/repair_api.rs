//! 报修 API HTTP 集成测试。
//!
//! - **无库降级**用例（`test_state()` 指向本机未监听端口）覆盖 401 / 前置 400 / 503 / 404；
//!   注意：无数据库时**无法完成鉴权**，故"越权 403/404""状态冲突 409""字段 400"必须在真实库用例验证，
//!   **不得**伪报为无库通过。
//! - **真实库**用例为单个 `#[ignore]`（避免并发用例互相干扰），需 `DATABASE_URL` 指向真实库：
//!   `DATABASE_URL=postgres://... cargo test --locked --test repair_api -- --ignored`
//!   用例自建 fixture（含 school 范围管理员），开始前 `purge` 自清理、结束再清理。

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::domain::ports::PasswordHasher;
use backend::infrastructure::password::Argon2PasswordHasher;
use backend::state::AppState;
use serde_json::Value;
use uuid::Uuid;

fn test_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        // 关闭验证码，避免无库用例受验证码链路影响（本文件不校验登录成功路径）。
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

const ENDPOINTS: [(&str, &str); 11] = [
    ("GET", "/repair-categories"),
    ("POST", "/repairs"),
    ("GET", "/repairs"),
    ("GET", "/repairs/00000000-0000-0000-0000-000000000001"),
    (
        "GET",
        "/repairs/00000000-0000-0000-0000-000000000001/events",
    ),
    (
        "POST",
        "/repairs/00000000-0000-0000-0000-000000000001/confirm-completion",
    ),
    ("GET", "/admin/repairs"),
    ("GET", "/admin/repairs/00000000-0000-0000-0000-000000000001"),
    (
        "POST",
        "/admin/repairs/00000000-0000-0000-0000-000000000001/accept",
    ),
    (
        "POST",
        "/admin/repairs/00000000-0000-0000-0000-000000000001/start",
    ),
    (
        "POST",
        "/admin/repairs/00000000-0000-0000-0000-000000000001/request-confirmation",
    ),
];

#[tokio::test]
async fn endpoints_require_authentication() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    for (method, path) in ENDPOINTS {
        let request = match method {
            "GET" => client.get(format!("{base}{path}")),
            _ => client.post(format!("{base}{path}")),
        };
        let response = request.send().await.expect("request without token");
        assert_eq!(response.status(), 401, "{method} {path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["code"], 401);
        assert_eq!(body["error_code"], "UNAUTHORIZED");
        assert!(body["request_id"].as_str().unwrap().starts_with("req_"));
    }
}

#[tokio::test]
async fn invalid_params_return_400_before_auth() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    let cases = [
        "/repairs?status=closed",
        "/repairs?page=0",
        "/repairs?page_size=101",
        "/repairs?page=abc",
        "/admin/repairs?school_id=not-a-uuid",
        "/admin/repairs?created_from=2026-13-99",
        "/repairs/not-a-uuid",
    ];
    for path in cases {
        let response = client
            .get(format!("{base}{path}"))
            .send()
            .await
            .expect("request invalid params");
        // 参数校验先于鉴权：非法输入即使未登录也返回 400。
        assert_eq!(response.status(), 400, "{path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["code"], 400, "{path}");
        assert_eq!(body["error_code"], "VALIDATION_ERROR", "{path}");
    }
}

#[tokio::test]
async fn database_unavailable_returns_503() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    // 形态合法的令牌（64 位十六进制）使鉴权进入数据库访问阶段。
    let token = "a".repeat(64);
    for path in ["/repair-categories", "/repairs", "/admin/repairs"] {
        let response = client
            .get(format!("{base}{path}"))
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .await
            .expect("request with token but no database");
        assert_eq!(response.status(), 503, "{path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["error_code"], "SERVICE_UNAVAILABLE", "{path}");
    }
}

#[tokio::test]
async fn generic_patch_and_unknown_paths_are_404() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    let id = "00000000-0000-0000-0000-000000000001";
    let cases = [
        format!("{base}/repairs/{id}"),
        format!("{base}/admin/repairs/{id}"),
        format!("{base}/repairs/{id}/status"),
    ];
    for url in cases {
        let response = client
            .patch(url.clone())
            .send()
            .await
            .expect("request patch");
        // 通用 PATCH（含 /status）不被提供：稳定 404，且不因鉴权层变成 401。
        assert_eq!(response.status(), 404, "{url}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["error_code"], "NOT_FOUND", "{url}");
    }
}

// ---------------------------------------------------------------------------
// 真实数据库端到端（单用例，覆盖 REP-01…REP-10 与范围隔离）
// ---------------------------------------------------------------------------

fn real_config() -> AppConfig {
    let url = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .expect("DATABASE_URL must be set to run ignored real-database tests");
    AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some(url.clone()),
        // 关闭验证码：测试无法识别图片，登录链路以关闭验证码的方式验证。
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
        .expect("run migrations up to 0004");
    purge(&pool).await;
    pool
}

async fn purge(pool: &sqlx::PgPool) {
    let statements = [
        "DELETE FROM repair_ticket_events WHERE ticket_id IN \
         (SELECT id FROM repair_tickets WHERE creator_id IN \
          (SELECT id FROM users WHERE username LIKE 'repair_test_%'))",
        "DELETE FROM repair_tickets WHERE creator_id IN \
         (SELECT id FROM users WHERE username LIKE 'repair_test_%')",
        "DELETE FROM repair_categories WHERE school_id IN \
         (SELECT id FROM schools WHERE code LIKE 'repair-test-%')",
        "DELETE FROM user_roles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'repair_test_%')",
        "DELETE FROM student_profiles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'repair_test_%')",
        "DELETE FROM users WHERE username LIKE 'repair_test_%'",
        "DELETE FROM schools WHERE code LIKE 'repair-test-%'",
    ];
    for statement in statements {
        let _ = sqlx::query(statement).execute(pool).await;
    }
}

struct Fixture {
    student1: String,
    student2: String,
    admin1: String,
    admin2: String,
    category1: Uuid,
    school1: Uuid,
    school2: Uuid,
}

async fn seed(pool: &sqlx::PgPool, config: &AppConfig) -> Fixture {
    let password = "repair-test-password";
    let hash = Argon2PasswordHasher::from_config(config)
        .hash(password)
        .expect("hash demo password");

    let school1 = Uuid::new_v4();
    let school2 = Uuid::new_v4();
    for school in [school1, school2] {
        sqlx::query("INSERT INTO schools (id, name, code) VALUES ($1, $2, $3)")
            .bind(school)
            .bind("repair test school")
            .bind(format!("repair-test-{}", Uuid::new_v4().simple()))
            .execute(pool)
            .await
            .expect("insert school");
    }

    let category1 = Uuid::new_v4();
    let category2 = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO repair_categories (id, school_id, name, code, enabled, sort_order) \
         VALUES ($1, $2, '水电维修', 'WATER', true, 1)",
    )
    .bind(category1)
    .bind(school1)
    .execute(pool)
    .await
    .expect("insert category 1");
    sqlx::query(
        "INSERT INTO repair_categories (id, school_id, name, code, enabled, sort_order) \
         VALUES ($1, $2, '他校分类', 'OTHER', true, 1)",
    )
    .bind(category2)
    .bind(school2)
    .execute(pool)
    .await
    .expect("insert category 2");
    sqlx::query(
        "INSERT INTO repair_categories (id, school_id, name, code, enabled, sort_order) \
         VALUES ($1, $2, '停用分类', 'OFF', false, 2)",
    )
    .bind(Uuid::new_v4())
    .bind(school1)
    .execute(pool)
    .await
    .expect("insert disabled category");

    let student1 = seed_account(pool, &hash, school1, "student").await;
    let student2 = seed_account(pool, &hash, school1, "student").await;
    let admin1 = seed_account(pool, &hash, school1, "admin").await;
    let admin2 = seed_account(pool, &hash, school2, "admin").await;

    Fixture {
        student1,
        student2,
        admin1,
        admin2,
        category1,
        school1,
        school2,
    }
}

/// 建账号：`kind` 决定角色（学生带 self 角色与学生资料；管理员为 school 范围 `service_admin`）。
async fn seed_account(pool: &sqlx::PgPool, hash: &str, school: Uuid, kind: &str) -> String {
    let user_id = Uuid::new_v4();
    let username = format!("repair_test_{}_{}", kind, Uuid::new_v4().simple());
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
        .expect("insert student profile");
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

async fn cleanup(pool: &sqlx::PgPool) {
    purge(pool).await;
}

async fn login(client: &reqwest::Client, base: &str, username: &str) -> String {
    let response = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": username, "password": "repair-test-password" }))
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

async fn get_json(client: &reqwest::Client, url: String, token: &str) -> (u16, Value) {
    let response = client
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("request get");
    let status = response.status().as_u16();
    (status, response.json().await.expect("json body"))
}

async fn post_json(
    client: &reqwest::Client,
    url: String,
    token: &str,
    body: Value,
) -> (u16, Value) {
    let response = client
        .post(url)
        .header("Authorization", format!("Bearer {token}"))
        .json(&body)
        .send();
    let response = response.await.expect("request post");
    let status = response.status().as_u16();
    (status, response.json().await.expect("json body"))
}

#[tokio::test]
#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]
async fn repair_flow_with_real_database() {
    let config = real_config();
    let pool = real_pool(&config).await;
    let fixture = seed(&pool, &config).await;
    let base = spawn_server_with(AppState::new(config.clone())).await;
    let client = reqwest::Client::new();

    let student = login(&client, &base, &fixture.student1).await;
    let student2 = login(&client, &base, &fixture.student2).await;
    let admin1 = login(&client, &base, &fixture.admin1).await;
    let admin2 = login(&client, &base, &fixture.admin2).await;

    // 分类：本校启用分类可见，停用/他校不可见（REP：分类范围隔离）。
    let (status, categories) =
        get_json(&client, format!("{base}/repair-categories"), &student).await;
    assert_eq!(status, 200);
    let items = categories["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "仅本校启用分类可见");
    assert_eq!(items[0]["id"], fixture.category1.to_string());

    // REP-02：必填字段缺失 → 400 + details.field。
    let payload = serde_json::json!({
        "category_id": fixture.category1, "building": "", "room": "302", "description": "漏水"
    });
    let (status, body) = post_json(&client, format!("{base}/repairs"), &student, payload).await;
    assert_eq!(status, 400);
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
    assert_eq!(body["details"]["field"], "building");

    // 他校分类 → 404（不泄露存在性）。
    let payload = serde_json::json!({
        "category_id": Uuid::new_v4(), "building": "5号楼", "room": "302", "description": "漏水"
    });
    let (status, _) = post_json(&client, format!("{base}/repairs"), &student, payload).await;
    assert_eq!(status, 404);

    // REP-01：创建成功 → 201 + ticket_no；状态 submitted。
    let client_request_id = Uuid::new_v4().to_string();
    let payload = serde_json::json!({
        "category_id": fixture.category1, "building": "5号宿舍楼", "room": "302",
        "location_detail": "卫生间", "description": "水龙头持续漏水",
        "client_request_id": client_request_id
    });
    let (status, body) = post_json(
        &client,
        format!("{base}/repairs"),
        &student,
        payload.clone(),
    )
    .await;
    assert_eq!(status, 201, "创建应返回 201：{body}");
    assert_eq!(body["code"], 201);
    let ticket_id = body["data"]["id"].as_str().unwrap().to_string();
    assert!(
        body["data"]["ticket_no"]
            .as_str()
            .unwrap()
            .starts_with("REP-")
    );
    assert_eq!(body["data"]["status"], "submitted");

    // REP-10：同 client_request_id 重复提交 → 409 且不产生重复工单。
    let (status, body) = post_json(&client, format!("{base}/repairs"), &student, payload).await;
    assert_eq!(status, 409);
    assert_eq!(body["error_code"], "CONFLICT");

    // REP-03：本人列表只含本人工单。
    let (status, body) = get_json(&client, format!("{base}/repairs"), &student).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["total"], 1);
    assert_eq!(body["data"]["page"], 1);
    assert_eq!(body["data"]["page_size"], 20);

    // 详情 + 事件（创建事件 old_status=null）。
    let (status, detail) = get_json(&client, format!("{base}/repairs/{ticket_id}"), &student).await;
    assert_eq!(status, 200);
    assert_eq!(detail["data"]["status"], "submitted");
    let (status, events) = get_json(
        &client,
        format!("{base}/repairs/{ticket_id}/events"),
        &student,
    )
    .await;
    assert_eq!(status, 200);
    let items = events["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert!(items[0]["old_status"].is_null());
    assert_eq!(items[0]["new_status"], "submitted");

    // REP-04：他人访问 → 404（不泄露存在性）。
    let (status, _) = get_json(&client, format!("{base}/repairs/{ticket_id}"), &student2).await;
    assert_eq!(status, 404);

    // 学生执行管理员动作 → 403（角色不符）。
    let (status, body) = post_json(
        &client,
        format!("{base}/admin/repairs/{ticket_id}/accept"),
        &student,
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(body["error_code"], "FORBIDDEN");

    // submitted 直接 confirm-completion → 409（非法迁移，状态与事件不变）。
    let (status, body) = post_json(
        &client,
        format!("{base}/repairs/{ticket_id}/confirm-completion"),
        &student,
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(body["error_code"], "INVALID_STATE_TRANSITION");
    let (_, events) = get_json(
        &client,
        format!("{base}/repairs/{ticket_id}/events"),
        &student,
    )
    .await;
    assert_eq!(
        events["data"]["items"].as_array().unwrap().len(),
        1,
        "非法迁移不写事件"
    );

    // REP-05→REP-07：管理员受理 → 开始处理 → 请求确认。
    for (action, expected) in [
        ("accept", "accepted"),
        ("start", "processing"),
        ("request-confirmation", "pending_confirmation"),
    ] {
        let (status, body) = post_json(
            &client,
            format!("{base}/admin/repairs/{ticket_id}/{action}"),
            &admin1,
            serde_json::json!({}),
        )
        .await;
        assert_eq!(status, 200, "{action} 应成功：{body}");
        assert_eq!(body["data"]["status"], expected);
    }

    // 重复受理 → 409（并发/重复）。
    let (status, _) = post_json(
        &client,
        format!("{base}/admin/repairs/{ticket_id}/accept"),
        &admin1,
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, 409);

    // 管理员范围隔离：他校管理员看不到该工单。
    let (status, _) = get_json(
        &client,
        format!("{base}/admin/repairs/{ticket_id}"),
        &admin2,
    )
    .await;
    assert_eq!(status, 404);
    let (status, body) = get_json(&client, format!("{base}/admin/repairs"), &admin2).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["total"], 0);
    // 他校管理员显式筛选本校 school_id → 403。
    let (status, _) = get_json(
        &client,
        format!("{base}/admin/repairs?school_id={}", fixture.school1),
        &admin2,
    )
    .await;
    assert_eq!(status, 403);

    // REP-08：学生确认完成 → completed。
    let (status, body) = post_json(
        &client,
        format!("{base}/repairs/{ticket_id}/confirm-completion"),
        &student,
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["status"], "completed");

    // 事件不可变且升序：共 5 条（创建 + 3 次管理员迁移 + 完成）。
    let (_, events) = get_json(
        &client,
        format!("{base}/repairs/{ticket_id}/events"),
        &student,
    )
    .await;
    let items = events["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 5);
    let timeline: Vec<&str> = items
        .iter()
        .map(|item| item["new_status"].as_str().unwrap())
        .collect();
    assert_eq!(
        timeline,
        vec![
            "submitted",
            "accepted",
            "processing",
            "pending_confirmation",
            "completed"
        ]
    );

    // 管理员列表可见本校工单（范围过滤生效）。
    let (status, body) = get_json(
        &client,
        format!("{base}/admin/repairs?school_id={}", fixture.school1),
        &admin1,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["total"], 1);

    let _ = fixture.school2;
    cleanup(&pool).await;
}

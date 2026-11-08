//! 知识库文档入库 API 集成测试。
//!
//! - **无库降级**（`test_state()` 指向未监听端口）：7 个端点未认证 401、非法路径/查询 400（鉴权前）、
//!   `DELETE` 与存储静态路径统一 404。
//! - **真实库**单个 `#[ignore]`：上传 202 → 任务失败（无真实 AI key，必须失败为 `MODEL_NOT_CONFIGURED`，
//!   不得伪报成功）→ 详情 failed → 发布 422 → 重处理 202 → 他校 404。
//! - 真实 Chat/Embedding 调用（G1/G2/G3）本轮**未执行**。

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
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        "INGESTION_WORKER_ENABLED" => Some("false".to_string()),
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

async fn status_of(client: &reqwest::Client, base: &str, method: &str, path: &str) -> u16 {
    let request = match method {
        "GET" => client.get(format!("{base}{path}")),
        "POST" => client.post(format!("{base}{path}")),
        "DELETE" => client.delete(format!("{base}{path}")),
        other => panic!("unsupported method {other}"),
    };
    request.send().await.expect("request").status().as_u16()
}

#[tokio::test]
async fn knowledge_endpoints_require_authentication() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    let endpoints = [
        ("GET", "/admin/documents"),
        ("POST", "/admin/documents"),
        (
            "GET",
            "/admin/documents/00000000-0000-0000-0000-000000000001",
        ),
        (
            "GET",
            "/admin/documents/00000000-0000-0000-0000-000000000001/chunks",
        ),
        (
            "POST",
            "/admin/documents/00000000-0000-0000-0000-000000000001/reprocess",
        ),
        (
            "POST",
            "/admin/documents/00000000-0000-0000-0000-000000000001/publish",
        ),
        (
            "POST",
            "/admin/documents/00000000-0000-0000-0000-000000000001/archive",
        ),
    ];

    for (method, path) in endpoints {
        assert_eq!(
            status_of(&client, &base, method, path).await,
            401,
            "{method} {path} should require authentication"
        );
    }
}

#[tokio::test]
async fn invalid_parameters_are_rejected_before_authentication() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();

    for path in [
        "/admin/documents?page_size=101",
        "/admin/documents?page=0",
        "/admin/documents?status=unknown",
        "/admin/documents?effective_date=2026-13-01",
        "/admin/documents/not-a-uuid",
    ] {
        let (status, body) = request_json(&client, &base, "GET", path, None).await;
        assert_eq!(status, 400, "{path} should be rejected before auth");
        assert_eq!(body["error_code"], "VALIDATION_ERROR");
    }
}

#[tokio::test]
async fn delete_requires_auth_and_static_storage_paths_are_not_registered() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();

    let delete_status = status_of(
        &client,
        &base,
        "DELETE",
        "/admin/documents/00000000-0000-0000-0000-000000000001",
    )
    .await;
    // 删除文档已实现，未携带令牌时先被鉴权拦截（401），而非落到 404 兜底
    assert_eq!(delete_status, 401);

    let static_status = status_of(&client, &base, "GET", "/documents/2026/11/x.md").await;
    assert_eq!(static_status, 404);
}

async fn request_json(
    client: &reqwest::Client,
    base: &str,
    method: &str,
    path: &str,
    token: Option<&str>,
) -> (u16, Value) {
    let mut request = match method {
        "GET" => client.get(format!("{base}{path}")),
        "POST" => client.post(format!("{base}{path}")),
        other => panic!("unsupported method {other}"),
    };
    if let Some(token) = token {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let response = request.send().await.expect("request");
    let status = response.status().as_u16();
    let body: Value = response.json().await.expect("json body");
    (status, body)
}

// ---------------------------------------------------------------------------
// 真实库用例（本轮未执行；需要 DATABASE_URL 与 pgvector）
// ---------------------------------------------------------------------------

fn real_config() -> AppConfig {
    let url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set to run ignored real-database tests");
    AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some(url.clone()),
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        "INGESTION_WORKER_ENABLED" => Some("false".to_string()),
        // 真实 key 未提供：AI_* 保持空，入库必须以 MODEL_NOT_CONFIGURED 失败。
        "AI_BASE_URL" => Some(String::new()),
        "AI_API_KEY" => Some(String::new()),
        "AI_EMBEDDING_MODEL" => Some(String::new()),
        "STORAGE_ROOT" => Some(
            std::env::temp_dir()
                .join(format!("campuslife_knowledge_{}", Uuid::new_v4()))
                .to_string_lossy()
                .to_string(),
        ),
        _ => None,
    })
    .expect("real config")
}

async fn purge(pool: &sqlx::PgPool) {
    let statements = [
        "DELETE FROM audit_logs WHERE actor_id IN \
         (SELECT id FROM users WHERE username LIKE 'knowledge_test_%')",
        "DELETE FROM document_chunks WHERE document_id IN \
         (SELECT id FROM documents WHERE school_id IN \
          (SELECT id FROM schools WHERE code LIKE 'knowledge-test-%'))",
        "DELETE FROM ingestion_jobs WHERE document_id IN \
         (SELECT id FROM documents WHERE school_id IN \
          (SELECT id FROM schools WHERE code LIKE 'knowledge-test-%'))",
        "DELETE FROM documents WHERE school_id IN \
         (SELECT id FROM schools WHERE code LIKE 'knowledge-test-%')",
        "DELETE FROM user_roles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'knowledge_test_%')",
        "DELETE FROM student_profiles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'knowledge_test_%')",
        "DELETE FROM users WHERE username LIKE 'knowledge_test_%'",
        "DELETE FROM schools WHERE code LIKE 'knowledge-test-%'",
    ];
    for statement in statements {
        let _ = sqlx::query(statement).execute(pool).await;
    }
}

struct Fixture {
    global_admin: String,
    other_school_admin: String,
    school1: Uuid,
    school2: Uuid,
}

async fn seed(pool: &sqlx::PgPool, config: &AppConfig) -> Fixture {
    let password = "knowledge-test-password";
    let hash = Argon2PasswordHasher::from_config(config)
        .hash(password)
        .expect("hash password");

    let school1 = Uuid::new_v4();
    let school2 = Uuid::new_v4();
    for school in [school1, school2] {
        sqlx::query("INSERT INTO schools (id, name, code) VALUES ($1, $2, $3)")
            .bind(school)
            .bind("knowledge test school")
            .bind(format!("knowledge-test-{}", Uuid::new_v4().simple()))
            .execute(pool)
            .await
            .expect("insert school");
    }

    let global_admin = seed_admin(pool, &hash, "global", None).await;
    let other_school_admin = seed_admin(pool, &hash, "school", Some(school2)).await;

    Fixture {
        global_admin,
        other_school_admin,
        school1,
        school2,
    }
}

async fn seed_admin(
    pool: &sqlx::PgPool,
    hash: &str,
    scope_type: &str,
    scope_id: Option<Uuid>,
) -> String {
    let user_id = Uuid::new_v4();
    let username = format!("knowledge_test_admin_{}", Uuid::new_v4().simple());
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, status) VALUES ($1, $2, $3, 'active')",
    )
    .bind(user_id)
    .bind(&username)
    .bind(hash)
    .execute(pool)
    .await
    .expect("insert user");
    sqlx::query(
        "INSERT INTO user_roles (id, user_id, role, scope_type, scope_id) \
         VALUES ($1, $2, 'admin', $3, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(scope_type)
    .bind(scope_id)
    .execute(pool)
    .await
    .expect("insert knowledge role");
    username
}

async fn login(client: &reqwest::Client, base: &str, username: &str) -> String {
    let response = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": username,
            "password": "knowledge-test-password"
        }))
        .send()
        .await
        .expect("login request");
    assert_eq!(response.status(), 200, "login should succeed");
    let body: Value = response.json().await.expect("login json");
    body["data"]["access_token"]
        .as_str()
        .expect("access_token")
        .to_string()
}

fn multipart_body(
    boundary: &str,
    fields: &[(&str, String)],
    file_name: &str,
    mime: &str,
    content: &[u8],
) -> Vec<u8> {
    let mut body = Vec::new();
    for (key, value) in fields {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{key}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\nContent-Type: {mime}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(content);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

#[tokio::test]
#[ignore = "requires real PostgreSQL with pgvector and DATABASE_URL"]
async fn knowledge_flow_with_real_database() {
    let config = real_config();
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("connect database");
    backend::infrastructure::database::run_migrations(&pool)
        .await
        .expect("run migrations up to 0005");
    purge(&pool).await;
    let fixture = seed(&pool, &config).await;

    let state = AppState::new(config.clone());
    let base = spawn_server_with(state.clone()).await;
    let client = reqwest::Client::new();
    let token = login(&client, &base, &fixture.global_admin).await;

    let boundary = "----knowledge-test-boundary";
    let body = multipart_body(
        boundary,
        &[
            ("title", "学生手册（2026 版）".to_string()),
            ("issuing_authority", "教务处".to_string()),
            ("school_id", fixture.school1.to_string()),
            ("version_label", "2026".to_string()),
        ],
        "handbook.md",
        "text/markdown",
        "# 第三章 学籍\n第十二条 学生申请缓考须在考前提交。\n".as_bytes(),
    );

    let upload = client
        .post(format!("{base}/admin/documents"))
        .header("Authorization", format!("Bearer {token}"))
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(body)
        .send()
        .await
        .expect("upload request");
    assert_eq!(upload.status(), 202, "upload should be accepted");
    let upload_body: Value = upload.json().await.expect("upload json");
    assert_eq!(upload_body["data"]["status"], "queued");
    assert_eq!(upload_body["data"]["document_status"], "uploaded");
    let document_id = upload_body["data"]["document_id"]
        .as_str()
        .expect("document_id")
        .to_string();
    let job_id = upload_body["data"]["ingestion_job_id"]
        .as_str()
        .expect("job_id")
        .parse::<Uuid>()
        .expect("job uuid");

    // 无真实 AI key：直接执行任务，必须以 MODEL_NOT_CONFIGURED 失败，而不是伪成功。
    let job_row: (Uuid, Uuid, String, Option<String>, i32, i32, String) = sqlx::query_as(
        "SELECT id, document_id, status, stage, attempts, max_attempts, \
                COALESCE(error_code, '') FROM ingestion_jobs WHERE id = $1",
    )
    .bind(job_id)
    .fetch_one(&pool)
    .await
    .expect("load job");
    let job = backend::domain::knowledge::JobRecord {
        id: job_row.0,
        document_id: job_row.1,
        status: backend::domain::knowledge::JobStatus::from_str(&job_row.2).expect("status"),
        stage: job_row
            .3
            .as_deref()
            .and_then(backend::domain::knowledge::JobStage::from_str),
        attempts: job_row.4,
        max_attempts: job_row.5,
        error_code: None,
        error_message: None,
        next_attempt_at: None,
        heartbeat_at: None,
        started_at: None,
        finished_at: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    state
        .ingestion
        .process_job(job)
        .await
        .expect("process job returns ok after marking failed");

    let (detail_status, detail) = request_json(
        &client,
        &base,
        "GET",
        &format!("/admin/documents/{document_id}"),
        Some(&token),
    )
    .await;
    assert_eq!(detail_status, 200);
    assert_eq!(detail["data"]["document"]["status"], "failed");
    assert_eq!(detail["data"]["job"]["error_code"], "MODEL_NOT_CONFIGURED");
    assert_eq!(detail["data"]["document"]["chunk_count"], 0);

    // 未成功入库不得发布（422），且不能泄露文件存储 key。
    let (publish_status, publish) = request_json(
        &client,
        &base,
        "POST",
        &format!("/admin/documents/{document_id}/publish"),
        Some(&token),
    )
    .await;
    assert_eq!(publish_status, 422);
    assert_eq!(publish["error_code"], "BUSINESS_RULE_VIOLATION");
    assert!(detail["data"]["document"].get("storage_key").is_none());

    // 失败文档可重处理（202）。
    let (reprocess_status, reprocess) = request_json(
        &client,
        &base,
        "POST",
        &format!("/admin/documents/{document_id}/reprocess"),
        Some(&token),
    )
    .await;
    assert_eq!(reprocess_status, 202);
    assert_eq!(reprocess["data"]["status"], "queued");

    // 他校（school scope）管理员不可见该文档 → 404。
    let other_token = login(&client, &base, &fixture.other_school_admin).await;
    let (cross_status, cross) = request_json(
        &client,
        &base,
        "GET",
        &format!("/admin/documents/{document_id}"),
        Some(&other_token),
    )
    .await;
    assert_eq!(cross_status, 404);
    assert_eq!(cross["error_code"], "NOT_FOUND");

    purge(&pool).await;
    let _ = tokio::fs::remove_dir_all(&config.storage_root).await;
    let _ = fixture.school2;
}

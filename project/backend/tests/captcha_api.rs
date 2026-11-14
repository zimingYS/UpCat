//! 图形验证码 API HTTP 集成测试。
//!
//! - 无库降级用例（`test_state()` 指向本机未监听端口）验证发放形状、验证码缺失 400、
//!   验证码错误 400（独立文案，不再与密码错误混淆）、以及 `code_key` 一次性语义。
//! - 真实数据库端到端用例以 `#[ignore]` 标注，需 `DATABASE_URL` 指向运行中的 `campuslife-db`：
//!   `DATABASE_URL=postgres://campuslife:change_me@127.0.0.1:5432/campuslife \
//!    cargo test --locked --test captcha_api -- --ignored`
//!   用例自建临时用户、结束时清理（purge）。
//!
//! 说明：验证码答案对上层隐藏，一次性语义借助"确定性种子签发器"复现答案后经 HTTP 验证。

use std::sync::Arc;

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::domain::captcha::generate_answer;
use backend::domain::ports::{CaptchaIssuer, PasswordHasher};
use backend::infrastructure::captcha::PngCaptchaIssuer;
use backend::infrastructure::password::Argon2PasswordHasher;
use backend::state::AppState;
use base64::Engine as _;
use rand::SeedableRng;
use rand::rngs::StdRng;
use serde_json::Value;
use uuid::Uuid;

const TEST_LENGTH: usize = 4;
const TEST_SEED: u64 = 20_261_031;

fn dead_port_config() -> AppConfig {
    AppConfig::from_vars(|key| match key {
        // 指向本机未监听端口：连接失败 -> 数据库不可用。
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        _ => None,
    })
    .expect("test config should load")
}

/// 默认 `CAPTCHA_ENABLED=true`（未显式关闭），验证码校验生效。
fn test_state() -> AppState {
    AppState::new(dead_port_config())
}

/// 注入确定性种子签发器：同一 seed 下答案可复现，用于一次性语义的可判定验证。
fn seeded_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CAPTCHA_LENGTH" => Some(TEST_LENGTH.to_string()),
        _ => None,
    })
    .expect("test config should load");
    let issuer: Arc<dyn CaptchaIssuer> = Arc::new(PngCaptchaIssuer::with_seed(
        300,
        1000,
        TEST_LENGTH,
        TEST_SEED,
    ));
    AppState::with_captcha_issuer(config, issuer)
}

fn expected_answer() -> String {
    generate_answer(TEST_LENGTH, &mut StdRng::seed_from_u64(TEST_SEED))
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

async fn fetch_code_key(client: &reqwest::Client, base: &str) -> Value {
    let response = client
        .get(format!("{base}/auth/captcha"))
        .send()
        .await
        .expect("request captcha");
    assert_eq!(response.status(), 200);
    response.json().await.expect("captcha json")
}

#[tokio::test]
async fn captcha_endpoint_returns_png_data_uri() {
    let base = spawn_server().await;
    let body = fetch_code_key(&reqwest::Client::new(), &base).await;

    assert_eq!(body["code"], 200);
    assert!(body.get("error_code").is_none());

    let code_key = body["data"]["code_key"].as_str().expect("code_key");
    assert!(!code_key.is_empty());

    let picture = body["data"]["captcha_picture"]
        .as_str()
        .expect("captcha_picture");
    let encoded = picture
        .strip_prefix("data:image/png;base64,")
        .expect("captcha_picture 应以 data:image/png;base64, 开头");
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("captcha_picture base64 应可解码");
    // PNG 魔数。
    assert!(decoded.starts_with(&[0x89, b'P', b'N', b'G']));
    assert!(decoded.len() > 100);
}

#[tokio::test]
async fn login_without_security_code_returns_400() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": "secret" }))
        .send()
        .await
        .expect("request login");

    assert_eq!(response.status(), 400);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 400);
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
    assert_eq!(body["data"], serde_json::Value::Null);
}

#[tokio::test]
async fn wrong_security_code_returns_400_with_captcha_message() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    let captcha = fetch_code_key(&client, &base).await;
    let code_key = captcha["data"]["code_key"].as_str().expect("code_key");

    let response = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": "demo",
            "password": "secret",
            "code_key": code_key,
            "security_code": "zzzz"
        }))
        .send()
        .await
        .expect("request login");

    assert_eq!(response.status(), 400);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 400);
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
    // 验证码在账号查询之前校验，可独立提示且不泄露账号是否存在。
    assert_eq!(body["message"], "验证码错误，请重新输入");
}

#[tokio::test]
async fn captcha_is_single_use() {
    let base = spawn_server_with(seeded_state()).await;
    let client = reqwest::Client::new();
    let captcha = fetch_code_key(&client, &base).await;
    let code_key = captcha["data"]["code_key"]
        .as_str()
        .expect("code_key")
        .to_string();
    let security_code = expected_answer();

    // 第一次：验证码正确 -> 进入数据库阶段 -> 数据库不可用 -> 503（证明验证码已通过并消费）。
    let first = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": "demo",
            "password": "secret",
            "code_key": code_key,
            "security_code": security_code
        }))
        .send()
        .await
        .expect("first login");
    assert_eq!(first.status(), 503);

    // 第二次：同一 code_key 已被消费 -> 验证码失败 -> 400（一次性语义）。
    let second = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": "demo",
            "password": "secret",
            "code_key": code_key,
            "security_code": security_code
        }))
        .send()
        .await
        .expect("second login");
    assert_eq!(second.status(), 400);
    let body: Value = second.json().await.expect("json body");
    assert_eq!(body["message"], "验证码错误，请重新输入");
}

#[tokio::test]
async fn captcha_disabled_ignores_code_fields() {
    // 演示/联调开关：CAPTCHA_ENABLED=false 时忽略验证码字段，直接进入数据库阶段（本机无库 -> 503）。
    let config = AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        _ => None,
    })
    .expect("test config should load");
    let base = spawn_server_with(AppState::new(config)).await;

    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": "secret" }))
        .send()
        .await
        .expect("request login");
    assert_eq!(response.status(), 503);
}

// ---------------------------------------------------------------------------
// 真实数据库（campuslife-db）端到端用例：默认 ignored，需 DATABASE_URL 环境变量。
// ---------------------------------------------------------------------------

const USERNAME_PREFIX: &str = "captcha_test_";

fn real_config() -> AppConfig {
    let url = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .expect("DATABASE_URL must be set to run ignored real-database tests");
    AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some(url.clone()),
        "CAPTCHA_LENGTH" => Some(TEST_LENGTH.to_string()),
        _ => None,
    })
    .expect("real config")
}

async fn purge_fixtures(pool: &sqlx::PgPool) {
    let statements = [
        "DELETE FROM auth_sessions WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'captcha_test_%')",
        "DELETE FROM user_roles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'captcha_test_%')",
        "DELETE FROM users WHERE username LIKE 'captcha_test_%'",
    ];
    for statement in statements {
        let _ = sqlx::query(statement).execute(pool).await;
    }
}

#[tokio::test]
#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]
async fn login_with_real_database_consumes_captcha_once() {
    let config = real_config();
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("connect real database");
    backend::infrastructure::database::run_migrations(&pool)
        .await
        .expect("run migrations");
    purge_fixtures(&pool).await;

    let user_id = Uuid::new_v4();
    let username = format!("{USERNAME_PREFIX}{}", Uuid::new_v4().simple());
    let password = "captcha-test-password".to_string();
    let password_hash = Argon2PasswordHasher::from_config(&config)
        .hash(&password)
        .expect("hash demo password");

    sqlx::query(
        "INSERT INTO users (id, username, password_hash, status) VALUES ($1, $2, $3, 'active')",
    )
    .bind(user_id)
    .bind(&username)
    .bind(&password_hash)
    .execute(&pool)
    .await
    .expect("insert user");

    sqlx::query(
        "INSERT INTO user_roles (id, user_id, role, scope_type, scope_id) \
         VALUES ($1, $2, 'student', 'self', NULL)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .execute(&pool)
    .await
    .expect("insert role");

    let issuer: Arc<dyn CaptchaIssuer> = Arc::new(PngCaptchaIssuer::with_seed(
        300,
        1000,
        TEST_LENGTH,
        TEST_SEED,
    ));
    let base = spawn_server_with(AppState::with_captcha_issuer(config.clone(), issuer)).await;
    let client = reqwest::Client::new();

    let captcha = fetch_code_key(&client, &base).await;
    let code_key = captcha["data"]["code_key"]
        .as_str()
        .expect("code_key")
        .to_string();
    let security_code = expected_answer();

    // 正确验证码 + 正确账号密码 -> 200。
    let ok = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "code_key": code_key,
            "security_code": security_code
        }))
        .send()
        .await
        .expect("login ok");
    assert_eq!(ok.status(), 200);
    let ok_body: Value = ok.json().await.expect("ok json");
    assert_eq!(ok_body["code"], 200);
    assert!(ok_body["data"]["access_token"].is_string());

    // 同码复用 -> 400（一次性）。
    let reuse = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "code_key": code_key,
            "security_code": security_code
        }))
        .send()
        .await
        .expect("reuse login");
    assert_eq!(reuse.status(), 400);
    let reuse_body: Value = reuse.json().await.expect("reuse json");
    assert_eq!(reuse_body["message"], "验证码错误，请重新输入");

    purge_fixtures(&pool).await;
}

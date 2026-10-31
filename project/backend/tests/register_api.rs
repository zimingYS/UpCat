//! 注册 API HTTP 集成测试。
//!
//! - 无库降级用例（`test_state()` 指向本机未监听端口）验证：缺验证码 400、验证码错误 400、
//!   通过验证码后进入落库阶段（数据库不可用 → 503）、用户名/密码规则 400。
//! - 真实数据库端到端用例以 `#[ignore]` 标注，需 `DATABASE_URL` 指向运行中的 `campuslife-db`：
//!   `DATABASE_URL=postgres://campuslife:change_me@127.0.0.1:5432/campuslife \
//!    cargo test --locked --test register_api -- --ignored`
//!   用例自建临时用户、结束时清理（purge）。
//!
//! 说明：验证码答案对上层隐藏；规则/通过路径借助"确定性种子签发器"复现答案后经 HTTP 验证。

use std::sync::Arc;

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::domain::captcha::generate_answer;
use backend::domain::ports::CaptchaIssuer;
use backend::infrastructure::captcha::PngCaptchaIssuer;
use backend::state::AppState;
use rand::SeedableRng;
use rand::rngs::StdRng;
use serde_json::Value;
use uuid::Uuid;

const TEST_LENGTH: usize = 4;
const TEST_SEED: u64 = 20_261_031;

fn seeded_config() -> AppConfig {
    AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CAPTCHA_LENGTH" => Some(TEST_LENGTH.to_string()),
        _ => None,
    })
    .expect("test config should load")
}

fn seeded_state() -> AppState {
    let issuer: Arc<dyn CaptchaIssuer> = Arc::new(PngCaptchaIssuer::with_seed(
        300,
        1000,
        TEST_LENGTH,
        TEST_SEED,
    ));
    AppState::with_captcha_issuer(seeded_config(), issuer)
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
    spawn_server_with(seeded_state()).await
}

async fn fetch_code_key(client: &reqwest::Client, base: &str) -> String {
    let response = client
        .get(format!("{base}/auth/captcha"))
        .send()
        .await
        .expect("request captcha");
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("captcha json");
    body["data"]["code_key"]
        .as_str()
        .expect("code_key")
        .to_string()
}

#[tokio::test]
async fn register_without_captcha_returns_400() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({ "username": "newbie", "password": "secret123" }))
        .send()
        .await
        .expect("request register");

    assert_eq!(response.status(), 400);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 400);
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn register_with_wrong_captcha_returns_400() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    let code_key = fetch_code_key(&client, &base).await;

    let response = client
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({
            "username": "newbie",
            "password": "secret123",
            "code_key": code_key,
            "security_code": "zzzz"
        }))
        .send()
        .await
        .expect("request register");

    assert_eq!(response.status(), 400);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
    assert_eq!(body["message"], "验证码错误或已过期");
}

#[tokio::test]
async fn register_with_valid_captcha_reaches_database() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();
    let code_key = fetch_code_key(&client, &base).await;

    // 验证码正确 -> 进入用户名唯一性查询 -> 数据库不可用 -> 503。
    let response = client
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({
            "username": "newbie",
            "password": "secret123",
            "code_key": code_key,
            "security_code": expected_answer()
        }))
        .send()
        .await
        .expect("request register");

    assert_eq!(response.status(), 503);
    let body: Value = response.json().await.expect("json body");
    assert_eq!(body["error_code"], "SERVICE_UNAVAILABLE");
}

#[tokio::test]
async fn register_rejects_invalid_username_or_password() {
    let base = spawn_server().await;
    let client = reqwest::Client::new();

    // 密码过短（验证码通过后才校验规则）。
    let code_key = fetch_code_key(&client, &base).await;
    let short_password = client
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({
            "username": "newbie",
            "password": "12345",
            "code_key": code_key,
            "security_code": expected_answer()
        }))
        .send()
        .await
        .expect("request register");
    assert_eq!(short_password.status(), 400);

    // 用户名含非字母数字。
    let code_key = fetch_code_key(&client, &base).await;
    let bad_username = client
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({
            "username": "new bie!",
            "password": "secret123",
            "code_key": code_key,
            "security_code": expected_answer()
        }))
        .send()
        .await
        .expect("request register");
    assert_eq!(bad_username.status(), 400);
    let body: Value = bad_username.json().await.expect("json body");
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn register_captcha_disabled_reaches_database() {
    let config = AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        _ => None,
    })
    .expect("test config should load");
    let base = spawn_server_with(AppState::new(config)).await;

    let response = reqwest::Client::new()
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({ "username": "newbie", "password": "secret123" }))
        .send()
        .await
        .expect("request register");
    // 关闭验证码后直接进入落库阶段 -> 数据库不可用 -> 503。
    assert_eq!(response.status(), 503);
}

// ---------------------------------------------------------------------------
// 真实数据库（campuslife-db）端到端用例：默认 ignored，需 DATABASE_URL 环境变量。
// ---------------------------------------------------------------------------

const USERNAME_PREFIX: &str = "register_test_";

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
         (SELECT id FROM users WHERE username LIKE 'register_test_%')",
        "DELETE FROM user_roles WHERE user_id IN \
         (SELECT id FROM users WHERE username LIKE 'register_test_%')",
        "DELETE FROM users WHERE username LIKE 'register_test_%'",
    ];
    for statement in statements {
        let _ = sqlx::query(statement).execute(pool).await;
    }
}

#[tokio::test]
#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]
async fn register_creates_account_and_rejects_duplicate() {
    let config = real_config();
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("connect real database");
    backend::infrastructure::database::run_migrations(&pool)
        .await
        .expect("run migrations");
    purge_fixtures(&pool).await;

    let issuer: Arc<dyn CaptchaIssuer> = Arc::new(PngCaptchaIssuer::with_seed(
        300,
        1000,
        TEST_LENGTH,
        TEST_SEED,
    ));
    let base = spawn_server_with(AppState::with_captcha_issuer(config.clone(), issuer)).await;
    let client = reqwest::Client::new();

    let username = format!("{USERNAME_PREFIX}{}", Uuid::new_v4().simple());
    let password = "register-test-password".to_string();

    // 1) 注册成功 -> 201。
    let code_key = fetch_code_key(&client, &base).await;
    let created = client
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "code_key": code_key,
            "security_code": expected_answer()
        }))
        .send()
        .await
        .expect("register");
    assert_eq!(created.status(), 201);
    let created_body: Value = created.json().await.expect("created json");
    assert_eq!(created_body["code"], 201);
    assert_eq!(created_body["data"]["username"], username);
    assert!(created_body["data"]["id"].is_string());

    // 2) 新账号可登录（验证码通过 -> 200）。
    let code_key = fetch_code_key(&client, &base).await;
    let login = client
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "code_key": code_key,
            "security_code": expected_answer()
        }))
        .send()
        .await
        .expect("login");
    assert_eq!(login.status(), 200);
    let login_body: Value = login.json().await.expect("login json");
    assert!(login_body["data"]["access_token"].is_string());

    // 3) 重复注册 -> 409 AUTH_USERNAME_TAKEN。
    let code_key = fetch_code_key(&client, &base).await;
    let duplicate = client
        .post(format!("{base}/auth/register"))
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "code_key": code_key,
            "security_code": expected_answer()
        }))
        .send()
        .await
        .expect("duplicate register");
    assert_eq!(duplicate.status(), 409);
    let duplicate_body: Value = duplicate.json().await.expect("duplicate json");
    assert_eq!(duplicate_body["error_code"], "AUTH_USERNAME_TAKEN");

    purge_fixtures(&pool).await;
}

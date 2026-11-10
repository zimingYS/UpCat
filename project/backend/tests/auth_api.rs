//! 认证 API HTTP 集成测试。
//!
//! 说明：本测试在**无数据库、无模型服务**的环境下运行（数据库指向本机未监听端口），
//! 验证降级与鉴权行为，**不代表真实服务/真实数据库连通**（对齐 `testing.md` §1）。
//! 需真实数据库的用例以 `#[ignore]` 标注，待沙箱可用时执行。

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::state::AppState;

fn test_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        // 指向本机未监听端口：连接失败 -> 数据库不可用。
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        // 本文件聚焦数据库降级与鉴权语义；关闭图形验证码以保持既有断言不变。
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        _ => None,
    })
    .expect("test config should load");

    AppState::new(config)
}

async fn spawn_server() -> String {
    let app = build_router(test_state());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind ephemeral port");
    let address = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve test app");
    });
    format!("http://{address}/api/v1")
}

#[tokio::test]
async fn login_returns_503_when_database_unavailable() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": "secret" }))
        .send()
        .await
        .expect("request login");

    assert_eq!(response.status(), 503);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 503);
    assert_eq!(body["error_code"], "SERVICE_UNAVAILABLE");
    assert_eq!(body["data"], serde_json::Value::Null);
    assert!(body["request_id"].is_string());
}

#[tokio::test]
async fn login_with_blank_credentials_is_validation_error() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "  ", "password": "" }))
        .send()
        .await
        .expect("request login");

    assert_eq!(response.status(), 400);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 400);
    assert_eq!(body["error_code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn me_without_token_returns_401() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/me"))
        .send()
        .await
        .expect("request me");

    assert_eq!(response.status(), 401);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "UNAUTHORIZED");
    assert!(body["request_id"].is_string());
}

#[tokio::test]
async fn me_with_malformed_token_returns_401() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/me"))
        .header("Authorization", "Bearer not-a-real-token")
        .send()
        .await
        .expect("request me");

    // 形态非法 -> 不依赖数据库，直接 401。
    assert_eq!(response.status(), 401);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn logout_without_token_returns_401() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/logout"))
        .send()
        .await
        .expect("request logout");

    assert_eq!(response.status(), 401);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn patch_me_without_token_returns_401() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .patch(format!("{base}/me"))
        .send()
        .await
        .expect("request patch me");

    // v1.1 已实现 PATCH /me（auth::me_patch）；未带凭证先命中鉴权，返回 401。
    assert_eq!(response.status(), 401);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn public_health_still_works() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/health"))
        .send()
        .await
        .expect("request health");

    assert_eq!(response.status(), 200);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 200);
}

// ---------------------------------------------------------------------------
// 需真实数据库/沙箱的用例：当前环境 Docker 不可用，标记为 ignored（阻塞/未执行）。
// 待 `database/compose.yaml` 沙箱启动并写入演示账号/种子后执行：
//   cargo test --locked --test auth_api -- --ignored
// ---------------------------------------------------------------------------

#[tokio::test]
#[ignore = "requires real PostgreSQL sandbox with seeded demo account (Docker unavailable in this environment)"]
async fn login_with_seeded_demo_account_returns_token() {
    // 前置：沙箱已启动，且存在 demo 账号（Argon2 真实哈希）。
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": "demo-password" }))
        .send()
        .await
        .expect("request login");

    assert_eq!(response.status(), 200);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 200);
    assert!(body["data"]["access_token"].is_string());
}

#[tokio::test]
#[ignore = "requires real PostgreSQL sandbox with seeded demo account (Docker unavailable in this environment)"]
async fn wrong_password_returns_401_without_account_enumeration() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": "wrong-password" }))
        .send()
        .await
        .expect("request login");

    assert_eq!(response.status(), 401);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 401);
    assert_eq!(body["error_code"], "AUTH_INVALID_CREDENTIALS");
}

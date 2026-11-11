//! 首页聚合 API HTTP 集成测试（无库降级）。
//!
//! 无库场景覆盖 401 / 前置 400 / 503 / fallback 404 / 回归。
//! 真实聚合需在真实库场景验证（需 `DATABASE_URL`）。

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::state::AppState;
use serde_json::Value;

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
        assert_eq!(response.status(), 400, "{path}");
        let body: Value = response.json().await.expect("json body");
        assert_eq!(body["error_code"], "VALIDATION_ERROR", "{path}");
        assert_eq!(body["details"]["field"], "date", "{path}");
    }
}

#[tokio::test]
async fn database_unavailable_returns_503() {
    let base = spawn_server().await;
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

    let patch_me = client
        .patch(format!("{base}/me"))
        .send()
        .await
        .expect("request patch me");
    // PATCH /me 已注册（auth::me_patch）；未携带凭证统一 401。
    assert_eq!(patch_me.status(), 401);
}

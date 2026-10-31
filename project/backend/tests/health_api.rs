//! 健康检查 HTTP 集成测试。
//!
//! 说明：本测试在**无数据库、无模型服务**的环境下运行，验证降级行为，
//! 不代表真实服务连通（对齐 project/docs/testing.md §1 与 INF-03）。

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::state::AppState;

fn test_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        // 指向本机未监听的端口，探测必然失败，用于验证 503 降级。
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CORS_ALLOWED_ORIGINS" => Some("http://localhost:5173".to_string()),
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
async fn health_returns_ok_without_database() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/health"))
        .send()
        .await
        .expect("request /health");

    assert_eq!(response.status(), 200);
    assert!(response.headers().contains_key("x-request-id"));

    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 200);
    assert_eq!(body["data"]["status"], "ok");
    assert!(body["data"]["version"].is_string());
    assert!(body["request_id"].is_string());
}

#[tokio::test]
async fn database_health_returns_service_unavailable() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/health/database"))
        .send()
        .await
        .expect("request /health/database");

    assert_eq!(response.status(), 503);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 503);
    assert_eq!(body["error_code"], "SERVICE_UNAVAILABLE");
    assert_eq!(body["data"], serde_json::Value::Null);
    assert!(body["request_id"].is_string());
}

#[tokio::test]
async fn unknown_route_returns_not_found() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/does-not-exist"))
        .send()
        .await
        .expect("request unknown route");

    assert_eq!(response.status(), 404);
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["code"], 404);
    assert_eq!(body["error_code"], "NOT_FOUND");
    assert!(body["request_id"].is_string());
}

#[tokio::test]
async fn incoming_request_id_is_echoed() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .get(format!("{base}/health"))
        .header("x-request-id", "trace-abc-123")
        .send()
        .await
        .expect("request /health");

    assert_eq!(
        response
            .headers()
            .get("x-request-id")
            .and_then(|value| value.to_str().ok()),
        Some("trace-abc-123")
    );
    let body: serde_json::Value = response.json().await.expect("json body");
    assert_eq!(body["request_id"], "trace-abc-123");
}

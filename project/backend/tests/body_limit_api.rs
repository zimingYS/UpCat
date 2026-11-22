//! 请求体体积限制测试（D-07 回归）。
//!
//! 修复点：axum extractor 的 `DefaultBodyLimit` 默认 2MB，会先于
//! `RequestBodyLimitLayer` 把上传请求在 2MiB 处掐掉；两者必须同步放宽。

use backend::api::router::build_router;
use backend::config::AppConfig;
use backend::state::AppState;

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

/// 体积限制收紧到 1MB 的配置（验证 413 封套）。
fn tight_state() -> AppState {
    let config = AppConfig::from_vars(|key| match key {
        "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:59999/demo".to_string()),
        "DATABASE_CONNECT_TIMEOUT_SECONDS" => Some("1".to_string()),
        "CAPTCHA_ENABLED" => Some("false".to_string()),
        "MAX_DOCUMENT_SIZE_MB" => Some("1".to_string()),
        "MAX_REQUEST_BODY_MB" => Some("1".to_string()),
        _ => None,
    })
    .expect("test config should load");
    AppState::new(config)
}

async fn spawn_server(state: AppState) -> String {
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

/// D-07 回归：3MB 请求体不得被 extractor 默认 2MB 上限拒绝（应进入业务校验/DB 降级）。
#[tokio::test]
async fn request_body_over_2mb_passes_extractor_limit() {
    let base = spawn_server(test_state()).await;
    let big_value = "x".repeat(3 * 1024 * 1024);
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": big_value }))
        .send()
        .await
        .expect("request login");

    // 修复前：413（DefaultBodyLimit 2MB 提前拦截）；
    // 修复后：进入 handler → 无库 503 / 校验 400，绝不 413。
    assert_ne!(
        response.status().as_u16(),
        413,
        "3MB body must not hit the extractor default 2MB limit"
    );
}

/// 体积上限确实在生效：1MB 配置下 2MB 请求体被拒。
///
/// 传输层细节：服务器在 body 未传完时提前响应会关连接（HTTP/1.1 必须），
/// 客户端可能表现为 413 封套或连接中止，二者皆算「限制生效」。
#[tokio::test]
async fn request_body_over_configured_limit_is_rejected() {
    let base = spawn_server(tight_state()).await;
    let big_value = "x".repeat(2 * 1024 * 1024);
    let response = reqwest::Client::new()
        .post(format!("{base}/auth/login"))
        .json(&serde_json::json!({ "username": "demo", "password": big_value }))
        .send()
        .await;

    match response {
        Ok(resp) => {
            // 走到了 413 封套：统一错误包络生效
            assert_eq!(resp.status().as_u16(), 413);
            let body: serde_json::Value = resp.json().await.expect("json body");
            assert_eq!(body["code"], 413);
            assert_eq!(body["error_code"], "FILE_TOO_LARGE");
        }
        Err(err) => {
            // 提前响应导致连接中止：同样证明请求被限制拒绝
            assert!(
                err.is_request() || err.is_connect(),
                "unexpected error kind: {err}"
            );
        }
    }
}

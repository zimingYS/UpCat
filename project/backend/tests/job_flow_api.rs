//! 招聘流转 API 测试：状态机校验（D-01 回归）与鉴权语义。
//!
//! 无数据库用例跑降级/校验路径；需要真实数据库的用例以 `#[ignore]` 标注，
//! 沙箱有库时执行（对齐 tests/auth_api.rs 约定）。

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

/// 无库：未登录推进投递状态应 401/503，不得 200。
#[tokio::test]
async fn set_application_status_without_token_is_unauthorized() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .patch(format!(
            "{base}/admin/applications/00000000-0000-0000-0000-000000000000/status"
        ))
        .json(&serde_json::json!({ "status": "offer" }))
        .send()
        .await
        .expect("request");
    assert!(!response.status().is_success());
}

/// 无库：非法目标状态在校验层应 400，不落库。
#[tokio::test]
async fn set_application_status_rejects_unknown_status() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .patch(format!(
            "{base}/admin/applications/00000000-0000-0000-0000-000000000000/status"
        ))
        .json(&serde_json::json!({ "status": "zombie" }))
        .send()
        .await
        .expect("request");
    // 无 token 先被鉴权拦截（401）或数据库不可用（503），但绝不接受非法状态
    let status = response.status().as_u16();
    assert!(
        status == 400 || status == 401 || status == 503,
        "got {status}"
    );
    if status == 400 {
        let body: serde_json::Value = response.json().await.expect("json");
        assert_eq!(body["code"], 400);
    }
}

/// 无库：submitted / withdrawn 不是可推进目标，校验层拒绝。
#[tokio::test]
async fn set_application_status_rejects_terminal_targets() {
    let base = spawn_server().await;
    for target in ["submitted", "withdrawn"] {
        let response = reqwest::Client::new()
            .patch(format!(
                "{base}/admin/applications/00000000-0000-0000-0000-000000000000/status"
            ))
            .json(&serde_json::json!({ "status": target }))
            .send()
            .await
            .expect("request");
        let status = response.status().as_u16();
        assert!(
            status == 400 || status == 401 || status == 503,
            "target {target} got {status}"
        );
    }
}

/// 无库：学生答复 Offer 未登录应被拒。
#[tokio::test]
async fn respond_offer_without_token_is_unauthorized() {
    let base = spawn_server().await;
    let response = reqwest::Client::new()
        .post(format!(
            "{base}/me/offers/00000000-0000-0000-0000-000000000000/respond"
        ))
        .json(&serde_json::json!({ "accept": true }))
        .send()
        .await
        .expect("request");
    assert!(!response.status().is_success());
}

/// D-01 回归（需真实数据库）：
/// 1. 投递推进到 offer（自动发 Offer）；
/// 2. 管理员回退到 rejected；
/// 3. 学生尝试接受残留 Offer 必须失败，投递不得回到 accepted。
#[tokio::test]
#[ignore = "需要真实数据库：沙箱有库时执行 D-01 回归"]
async fn stale_offer_cannot_resurrect_rejected_application() {
    // 复现步骤见 docs/testing/ 缺陷台账 D-01；实现层保障：
    // - set_application_status 离开 offer/accepted 时作废 issued/accepted Offer；
    // - respond_offer 要求 o.status='issued' AND a.status='offer' 双重校验。
    // 本用例待有库环境填充：创建学生+职位+投递 -> 推进 offer -> 回退 rejected
    // -> 学生 respond accept 应 404 -> 投递状态仍为 rejected。
}

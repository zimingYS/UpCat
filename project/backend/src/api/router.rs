//! 路由装配与公共中间件。

use axum::Router;
use axum::extract::Extension;
use axum::http::{HeaderValue, Method, header};
use axum::routing::get;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use crate::api::health;
use crate::api::middleware::request_id;
use crate::error::{ApiError, AppError, RequestId};
use crate::state::AppState;

/// 装配应用路由：`/api/v1` 前缀 + 统一 404 + request_id/日志/CORS/请求体限制。
pub fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state.config.cors_allowed_origins);
    let body_limit = (state.config.max_document_size_mb as usize).saturating_mul(1024 * 1024);

    let api: Router<AppState> = Router::new()
        .route("/health", get(health::health))
        .route("/health/database", get(health::health_database));

    Router::new()
        .nest("/api/v1", api)
        .fallback(not_found)
        .layer(axum::middleware::from_fn(request_id))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .layer(RequestBodyLimitLayer::new(body_limit))
        .with_state(state)
}

fn build_cors(origins: &[String]) -> CorsLayer {
    let layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    if origins.is_empty() {
        // 未配置白名单时不放开任意来源。
        return layer;
    }

    let allowed: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();
    layer.allow_origin(AllowOrigin::list(allowed))
}

/// 未匹配路由返回统一 404 包络。
async fn not_found(Extension(request_id): Extension<RequestId>) -> ApiError {
    AppError::not_found("接口不存在").into_api(request_id)
}

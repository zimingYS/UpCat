//! 路由装配与公共中间件。

use axum::Router;
use axum::extract::Extension;
use axum::http::{HeaderValue, Method, header};
use axum::routing::{get, patch, post};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use crate::api::auth_middleware::auth_guard;
use crate::api::middleware::request_id;
use crate::api::{auth, health, schedule};
use crate::error::{ApiError, AppError, RequestId};
use crate::state::AppState;

/// 装配应用路由：`/api/v1` 前缀 + 统一 404 + request_id/日志/CORS/请求体限制。
///
/// 公开路由显式列出（`/health*`、`/auth/login`）；受保护路由单独叠加鉴权中间件
/// （`route_layer`），避免误伤公开路由；未显式标公开的接口默认受保护。
pub fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state.config.cors_allowed_origins);
    let body_limit = (state.config.max_document_size_mb as usize).saturating_mul(1024 * 1024);

    let protected = Router::new()
        .route("/me", get(auth::me))
        .route("/auth/logout", post(auth::logout))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    let public = Router::new()
        .route("/health", get(health::health))
        .route("/health/database", get(health::health_database))
        .route("/auth/login", post(auth::login))
        // 图形验证码发放（公开）。
        .route("/auth/captcha", get(auth::captcha))
        // 注册（公开）。
        .route("/auth/register", post(auth::register))
        // 本轮未实现的 PATCH /me 显式返回 404（不受鉴权层影响）。
        .route("/me", patch(auth::me_patch_not_implemented));

    // 课表路由：先校验查询参数（非法 → 400，不触发数据库访问），再走统一鉴权。
    let schedule_routes = Router::new()
        .route("/semesters/current", get(schedule::current_semester))
        .route("/schedule/today", get(schedule::today))
        .route("/schedule/week", get(schedule::week))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .route_layer(axum::middleware::from_fn(schedule::validate_schedule_query));

    let api: Router<AppState> = public.merge(protected).merge(schedule_routes);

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

/// 未匹配路由返回统一 404 包络（如本轮未实现的 `PATCH /me`、`/system/info`）。
async fn not_found(Extension(request_id): Extension<RequestId>) -> ApiError {
    AppError::not_found("接口不存在").into_api(request_id)
}

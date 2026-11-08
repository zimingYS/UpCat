//! 路由装配与公共中间件。

use axum::Router;
use axum::extract::{Extension, Request};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use crate::api::auth_middleware::auth_guard;
use crate::api::middleware::request_id;
use crate::api::{
    auth, dashboard, health, institution, job, knowledge, notification, school, tag,
    user_manage,
};
use crate::error::{ApiError, AppError, ErrorCode, RequestId};
use crate::state::AppState;

/// 装配应用路由：`/api/v1` 前缀 + 统一 404 + request_id/日志/CORS/请求体限制。
pub fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state.config.cors_allowed_origins);
    let body_limit = (state.config.max_request_body_mb as usize).saturating_mul(1024 * 1024);

    let protected = Router::new()
        .route("/me", get(auth::me))
        .route("/auth/logout", post(auth::logout))
        .route("/schools", get(school::list_schools))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    let public = Router::new()
        .route("/health", get(health::health))
        .route("/health/database", get(health::health_database))
        .route("/auth/login", post(auth::login))
        .route("/auth/captcha", get(auth::captcha))
        .route("/auth/register", post(auth::register))
        .route("/me", patch(auth::me_patch_not_implemented))
        .route(
            "/me/dashboard",
            post(dashboard::method_not_implemented).patch(dashboard::method_not_implemented),
        );

    let dashboard_routes = Router::new()
        .route("/me/dashboard", get(dashboard::dashboard))
        .route("/admin/dashboard", get(dashboard::admin_dashboard))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .route_layer(axum::middleware::from_fn(
            dashboard::validate_dashboard_query,
        ));

    let document_routes = Router::new()
        .route(
            "/admin/documents",
            get(knowledge::list_documents).post(knowledge::upload_document),
        )
        .route("/admin/documents/stats", get(knowledge::document_stats))
        .route(
            "/admin/documents/search",
            axum::routing::post(knowledge::search_documents),
        )
        .route(
            "/admin/documents/{document_id}",
            get(knowledge::get_document)
                .put(knowledge::update_document)
                .delete(knowledge::delete_document),
        )
        .route(
            "/admin/documents/{document_id}/chunks",
            get(knowledge::list_document_chunks),
        )
        .route(
            "/admin/documents/{document_id}/reprocess",
            post(knowledge::reprocess_document),
        )
        .route(
            "/admin/documents/{document_id}/publish",
            post(knowledge::publish_document),
        )
        .route(
            "/admin/documents/{document_id}/archive",
            post(knowledge::archive_document),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .route_layer(axum::middleware::from_fn(
            knowledge::validate_document_request,
        ));

    let notification_routes = Router::new()
        .route("/notifications", get(notification::list_notifications))
        .route(
            "/notifications/{id}/read",
            post(notification::mark_notification_read),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    let api = Router::new()
        .merge(protected)
        .merge(public)
        .merge(dashboard_routes)
        .merge(document_routes)
        .merge(notification_routes)
        .merge(institution_routes(state.clone()))
        .merge(tag_routes(state.clone()))
        .merge(job_routes(state.clone()))
        .merge(user_manage_routes(state.clone()));

    Router::new()
        .nest("/api/v1", api)
        .fallback(not_found)
        .layer(axum::middleware::from_fn(request_id))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .layer(RequestBodyLimitLayer::new(body_limit))
        .layer(axum::middleware::from_fn(map_payload_too_large))
        .with_state(state)
}

/// 标签路由：三端可读 `GET /tags`；增删改仅 admin（application 层校验）。
#[allow(clippy::needless_pass_by_value)]
fn tag_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/tags", get(tag::list_tags))
        .route("/admin/tags", post(tag::create_tag))
        .route(
            "/admin/tags/{id}",
            axum::routing::put(tag::update_tag).delete(tag::delete_tag),
        )
        .route(
            "/admin/institutions/{id}/tags",
            axum::routing::put(tag::set_institution_tags),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 招聘路由：学生端只读已发布职位；教师端管本人职位；管理端管全站（权限在 application 层校验）。
#[allow(clippy::needless_pass_by_value)]
fn job_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/jobs", get(job::list_jobs))
        // 静态段优先于 {id} 参数段，二者不冲突
        .route("/jobs/facets", get(job::job_facets))
        .route("/jobs/{id}", get(job::get_job))
        .route(
            "/admin/jobs",
            get(job::list_managed_jobs).post(job::create_job),
        )
        .route("/admin/jobs/stats", get(job::job_stats))
        .route(
            "/admin/jobs/{id}",
            axum::routing::put(job::update_job).delete(job::delete_job),
        )
        .route("/admin/jobs/{id}/publish", post(job::publish_job))
        .route("/admin/jobs/{id}/close", post(job::close_job))
        .route(
            "/admin/jobs/{id}/tags",
            axum::routing::put(job::set_job_tags),
        )
        // 教师端：同一组 handler，服务层按角色把范围收窄到「本人发布的职位」
        .route(
            "/teacher/jobs",
            get(job::list_managed_jobs).post(job::create_job),
        )
        .route("/teacher/jobs/stats", get(job::job_stats))
        .route(
            "/teacher/jobs/{id}",
            axum::routing::put(job::update_job).delete(job::delete_job),
        )
        .route("/teacher/jobs/{id}/publish", post(job::publish_job))
        .route("/teacher/jobs/{id}/close", post(job::close_job))
        .route(
            "/teacher/jobs/{id}/tags",
            axum::routing::put(job::set_job_tags),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 院校专业库路由：查询对所有登录用户开放；写操作仅 admin（权限在 application 层校验）。
#[allow(clippy::needless_pass_by_value)]
fn institution_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/institutions",
            get(institution::list_institutions),
        )
        .route(
            "/institutions/{id}",
            get(institution::get_institution),
        )
        .route(
            "/institutions/{id}/favorite",
            post(institution::toggle_favorite),
        )
        .route(
            "/majors/{id}/admissions",
            get(institution::list_major_admissions),
        )
        .route("/me/study-targets", get(institution::list_favorites))
        .route(
            "/admin/institutions",
            post(institution::create_institution),
        )
        .route(
            "/admin/institutions/{id}",
            axum::routing::put(institution::update_institution)
                .delete(institution::delete_institution),
        )
        .route(
            "/admin/institutions/{id}/majors",
            post(institution::create_major),
        )
        .route(
            "/admin/majors/{id}",
            delete(institution::delete_major),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 用户管理路由：仅 admin（权限在 application 层校验）。
fn user_manage_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/admin/users",
            get(user_manage::list_users).post(user_manage::create_user),
        )
        .route(
            "/admin/users/{id}",
            axum::routing::put(user_manage::update_user).delete(user_manage::delete_user),
        )
        .route(
            "/admin/users/{id}/toggle-status",
            patch(user_manage::toggle_user_status),
        )
        .route_layer(axum::middleware::from_fn_with_state(state, auth_guard))
}

/// 将 tower-http 请求体上限产生的裸 413 改写为统一错误包络。
async fn map_payload_too_large(request: Request, next: Next) -> Response {
    let request_id = request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(|value| RequestId::parse_or_generate(Some(value)))
        .unwrap_or_else(RequestId::generate);

    let response = next.run(request).await;
    if response.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::coded(ErrorCode::FileTooLarge, "文件超过大小上限")
            .into_api(request_id)
            .into_response();
    }
    response
}

fn build_cors(origins: &[String]) -> CorsLayer {
    let layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    if origins.is_empty() {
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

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
    auth, dashboard, dictionary, hall, health, knowledge, mine, notice, notification, profile,
    repair, regulation, schedule, school, todo, user_manage,
};
use crate::error::{ApiError, AppError, ErrorCode, RequestId};
use crate::state::AppState;

/// 装配应用路由：`/api/v1` 前缀 + 统一 404 + request_id/日志/CORS/请求体限制。
///
/// 公开路由显式列出（`/health*`、`/auth/login`）；受保护路由单独叠加鉴权中间件
/// （`route_layer`），避免误伤公开路由；未显式标公开的接口默认受保护。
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
        // 图形验证码发放（公开）。
        .route("/auth/captcha", get(auth::captcha))
        // 注册（公开）。
        .route("/auth/register", post(auth::register))
        // 本轮未实现的 PATCH /me 显式返回 404（不受鉴权层影响）。
        .route("/me", patch(auth::me_patch_not_implemented))
        // 知识库文档不提供删除（KI-D19）：显式返回 404，避免被鉴权层拦成 401。
        .route(
            "/admin/documents/{document_id}",
            delete(knowledge::delete_not_implemented),
        )
        // 报修不提供允许客户端任意设置 status 的通用 PATCH（api.md §5.3 禁止项）：
        // 置于公开层以稳定返回 404，避免被鉴权层拦截成 401。
        .route("/repairs/{ticket_id}", patch(repair::patch_not_implemented))
        .route(
            "/admin/repairs/{ticket_id}",
            patch(repair::patch_not_implemented),
        )
        // 首页聚合仅支持 GET；其他方法显式 404（同理由，避免 401 掩盖"方法不存在"）。
        .route(
            "/me/dashboard",
            post(dashboard::method_not_implemented).patch(dashboard::method_not_implemented),
        );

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

    // 报修路由：先校验查询串/路径段（非法 → 400，不触发数据库访问），再走统一鉴权。
    let repair_routes = Router::new()
        .route("/repair-categories", get(repair::list_repair_categories))
        .route(
            "/repairs",
            get(repair::list_my_repairs).post(repair::create_repair),
        )
        .route("/repairs/{ticket_id}", get(repair::get_repair))
        .route(
            "/repairs/{ticket_id}/events",
            get(repair::list_repair_events),
        )
        .route(
            "/repairs/{ticket_id}/confirm-completion",
            post(repair::confirm_completion),
        )
        .route("/admin/repairs", get(repair::admin_list_repairs))
        .route("/admin/repairs/{ticket_id}", get(repair::admin_get_repair))
        .route(
            "/admin/repairs/{ticket_id}/accept",
            post(repair::accept_repair),
        )
        .route(
            "/admin/repairs/{ticket_id}/start",
            post(repair::start_repair),
        )
        .route(
            "/admin/repairs/{ticket_id}/request-confirmation",
            post(repair::request_confirmation),
        )
        // B5-S2（P1）：取消（本人）+ 退回/分派/重开（服务管理员）；复用下方两层中间件。
        .route("/repairs/{ticket_id}/cancel", post(repair::cancel_repair))
        .route(
            "/admin/repairs/{ticket_id}/reject",
            post(repair::reject_repair),
        )
        .route(
            "/admin/repairs/{ticket_id}/assign",
            post(repair::assign_repair),
        )
        .route(
            "/admin/repairs/{ticket_id}/reopen",
            post(repair::reopen_repair),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .route_layer(axum::middleware::from_fn(repair::validate_repair_request));

    // 首页聚合路由：先校验查询参数（非法 → 400，不触发数据库访问），再走统一鉴权。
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

    // 知识库路由：先校验路径/查询参数（非法 → 400，不触发数据库访问），再走统一鉴权。
    let document_routes = Router::new()
        .route(
            "/admin/documents",
            get(knowledge::list_documents).post(knowledge::upload_document),
        )
        .route(
            "/admin/documents/{document_id}",
            get(knowledge::get_document),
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

    // 通知路由：受保护（需鉴权）；按 user_id 隔离在 application 层完成。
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

    // 办事大厅路由：受保护（需鉴权）；按学校隔离在 application 层完成。
    let hall_routes = Router::new()
        .route("/hall/categories", get(hall::list_categories))
        .route("/hall/items", get(hall::list_items))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    // 个人历史路由：受保护（需鉴权）；按 user_id 隔离在 application 层完成。
    let profile_routes = Router::new()
        .route("/profile/chats", get(profile::list_chats))
        .route("/profile/feedbacks", get(profile::list_feedbacks))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    // 制度文件路由：只读，受统一鉴权保护。
    // 静态段 /regulations/categories 优先于动态段 /regulations/{id}（axum 自动优先静态）。
    let regulation_routes = Router::new()
        .route("/regulations", get(regulation::list_regulations))
        .route(
            "/regulations/categories",
            get(regulation::regulation_categories),
        )
        .route("/regulations/{id}", get(regulation::get_regulation))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    // 我的申请路由：受保护（需鉴权）；按 applicant_id = actor.user_id 隔离。
    let mine_routes = Router::new()
        .route("/applications", get(mine::list_applications))
        .route("/applications/{id}", get(mine::get_application))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    // 通知公告路由：受保护（需鉴权）；按 school_id 隔离。
    // 静态段 /notices/publishers 优先于动态段 /notices/{id}（axum 自动优先静态）。
    let notice_routes = Router::new()
        .route("/notices", get(notice::list_notices))
        .route("/notices/publishers", get(notice::list_publishers))
        .route("/notices/{id}", get(notice::get_notice))
        .route("/notices/{id}/read", post(notice::mark_notice_read))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    // 待办路由：受保护（需鉴权）；按 user_id 隔离。
    let todo_routes = Router::new()
        .route("/todos/stats", get(todo::todo_stats))
        .route("/todos", get(todo::list_todos).post(todo::create_todo))
        .route("/todos/{id}/complete", axum::routing::put(todo::complete_todo))
        .route("/todos/{id}", delete(todo::delete_todo))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    let api: Router<AppState> = public
        .merge(protected)
        .merge(schedule_routes)
        .merge(repair_routes)
        .merge(dashboard_routes)
        .merge(document_routes)
        .merge(regulation_routes)
        .merge(mine_routes)
        .merge(notice_routes)
        .merge(dict_routes(state.clone()))
        .merge(notification_routes)
        .merge(hall_routes)
        .merge(profile_routes)
        .merge(todo_routes)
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

/// 用户管理路由：仅 system_admin（权限在 application 层校验）。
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
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            auth_guard,
        ))
}

/// 字典路由：只读对已登录开放，写操作仅 system_admin（权限在 application 层校验）。
#[allow(clippy::needless_pass_by_value)]
fn dict_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/dictionaries", get(dictionary::list_dicts))
        .route("/dictionaries/{code}", get(dictionary::get_dict))
        .route(
            "/admin/dictionaries/categories",
            get(dictionary::admin_list_categories).post(dictionary::create_category),
        )
        .route(
            "/admin/dictionaries/categories/{code}/items",
            get(dictionary::admin_list_items),
        )
        .route(
            "/admin/dictionaries/items",
            post(dictionary::create_item),
        )
        .route(
            "/admin/dictionaries/items/{id}",
            axum::routing::put(dictionary::update_item).delete(dictionary::delete_item),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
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

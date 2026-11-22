//! 路由装配与公共中间件。

use axum::Router;
use axum::extract::{Extension, Request};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use crate::api::auth_middleware::auth_guard;
use crate::api::middleware::request_id;
use crate::api::{
    api_key, article, assessment, assistant, auth, avatar, consultation, dashboard, destination,
    health, institution, internal, job, job_flow, knowledge, monitor, notification, ops, plan,
    prompt, realtime, report, resume, site, stats, tag, user_manage,
};
use crate::error::{ApiError, AppError, ErrorCode, RequestId};
use crate::state::AppState;

/// 装配应用路由：`/api/v1` 前缀 + 统一 404 + request_id/日志/CORS/请求体限制。
pub fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state.config.cors_allowed_origins);
    let body_limit = (state.config.max_request_body_mb as usize).saturating_mul(1024 * 1024);

    let protected = Router::new()
        .route("/me", get(auth::me).patch(auth::me_patch))
        .route("/me/password", post(auth::me_password))
        // 头像：选用内置 / 上传 / 恢复默认（权限：登录即可改自己）
        .route(
            "/me/avatar",
            put(avatar::set_preset)
                .post(avatar::upload)
                .delete(avatar::remove),
        )
        .route("/me/feedbacks", get(assistant::my_feedbacks))
        .route("/me/applications", post(job_flow::apply_job))
        // 学生本人求职进展（投递 / 面试 / Offer，均为本人视角）
        .route("/me/applications", get(job_flow::my_applications))
        // 学生撤回投递（仅已投递 / 初筛中）
        .route(
            "/me/applications/{id}/withdraw",
            post(job_flow::withdraw_my_application),
        )
        .route("/me/interviews", get(job_flow::my_interviews))
        .route(
            "/me/interviews/{id}/confirm",
            post(job_flow::confirm_my_interview),
        )
        // 学生申请面试改期 / 说明无法参加
        .route(
            "/me/interviews/{id}/reschedule",
            post(job_flow::reschedule_my_interview),
        )
        .route("/me/offers", get(job_flow::my_offers))
        .route("/me/offers/{id}/respond", post(job_flow::respond_my_offer))
        // 职业测评（霍兰德 RIASEC）：量表说明 / 读取最近一次 / 提交一次测评 / 生成 AI 深度解读
        .route("/me/holland/scale", get(assessment::my_holland_scale))
        .route(
            "/me/holland",
            get(assessment::my_holland).post(assessment::submit_holland),
        )
        .route("/me/holland/report", post(assessment::my_holland_report))
        .route(
            "/me/resumes",
            get(resume::list_my_resumes).post(resume::create_my_resume),
        )
        .route("/me/resumes/upload", post(resume::upload_my_resume))
        .route(
            "/me/resumes/{id}/download",
            get(resume::download_resume_file),
        )
        .route(
            "/me/resumes/{id}",
            get(resume::get_my_resume)
                .patch(resume::update_my_resume)
                .delete(resume::delete_my_resume),
        )
        .route(
            "/me/resumes/{id}/ai-review",
            post(resume::ai_review_my_resume),
        )
        .route("/me/resumes/{id}/submit", post(resume::submit_my_resume))
        .route(
            "/me/resumes/{id}/primary",
            post(resume::set_primary_my_resume),
        )
        .route(
            "/me/destination",
            get(destination::my_destination).put(destination::upsert_destination),
        )
        .route(
            "/plan/targets",
            get(plan::list_targets).post(plan::create_target),
        )
        .route(
            "/plan/targets/{id}",
            patch(plan::update_target).delete(plan::delete_target),
        )
        .route("/plan/current", get(plan::current_plan))
        .route(
            "/plan/baseline",
            get(plan::get_baseline).put(plan::update_baseline),
        )
        .route("/plan/generate", post(plan::generate_plan))
        .route(
            "/plan/checkins",
            get(plan::list_checkins).post(plan::upsert_checkin),
        )
        // 教师确认去向：角色准入在 application 层（与职位管理同策略）
        .route("/teacher/destinations", get(destination::teacher_list))
        .route(
            "/teacher/destinations/{student_id}/review",
            post(destination::teacher_review),
        )
        // 教师名下学生名单（只看 advisor_id = 本人 的学生）
        .route("/teacher/students", get(user_manage::teacher_students))
        .route(
            "/teacher/students/{user_id}",
            get(user_manage::teacher_student_detail),
        )
        // 教师给本人名下学生发站内信（鉴权同上，越权 403）
        .route(
            "/teacher/students/{user_id}/notify",
            post(user_manage::notify_student),
        )
        .route("/auth/logout", post(auth::logout))
        // WebSocket 连接票据：Bearer 换一次性 ticket，避免令牌进 URL
        .route("/ws/ticket", post(realtime::issue_ws_ticket))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ));

    let public = Router::new()
        .route("/health", get(health::health))
        // 头像静态资源（公开）：`<img>` 标签无法携带 Bearer，头像本身非敏感内容
        .route("/avatars/presets", get(avatar::presets))
        .route("/avatars/presets/{key}", get(avatar::preset_file))
        .route("/avatars/uploads/{file}", get(avatar::upload_file))
        // 公司头像静态资源（公开）：职位卡片、投递与面试页用 `<img>` 直读
        .route("/company-logos/{file}", get(job::company_logo_file))
        .route("/health/database", get(health::health_database))
        .route("/health/cache", get(health::health_cache))
        // WebSocket 自查鉴权（票据由 `POST /ws/ticket` 签发，建连即作废）
        .route("/ws/notifications", get(realtime::notifications_ws))
        .route("/auth/login", post(auth::login))
        // 站点外观配置（公开读）：登录页未登录就要取壁纸分配；菜单/页面开关非敏感
        .route("/site/config", get(site::get_config))
        // 上传壁纸图片（公开）：登录页背景用 `<img>`/CSS 直读，无法携带 Bearer
        .route("/site/wallpapers/{file}", get(site::wallpaper_file))
        .route("/auth/captcha", get(auth::captcha))
        .route("/auth/register", post(auth::register))
        // 内网工具接口：服务令牌鉴权（不走用户令牌），未配置 INTERNAL_TOKEN 时 503
        .route("/internal/tools/rag", post(internal::rag_search))
        // 院校库检索：AI 的 school_search 节点回调（分数线/位次/层次对比类问题）
        .route("/internal/tools/schools", post(internal::school_search))
        // L2 个人上下文工具（Wave A）：必须带 X-Context-Token，uid 只取令牌声明
        .route(
            "/internal/tools/profile_context",
            post(internal::profile_context),
        )
        .route("/internal/tools/job_match", post(internal::job_match))
        // 运行时密钥回查：管理端为准，Python/Rust 各自带 TTL 缓存调用
        .route("/internal/tools/api-key", get(internal::api_key))
        // 兼容旧路径（等价于 ?kind=search），便于滚动升级时不中断
        .route("/internal/tools/search-key", get(internal::api_key))
        // 提示词库：AI 服务读启用项拼 system prompt（60s 缓存，后台改完即生效）
        .route("/internal/tools/prompts", get(internal::prompts))
        .route(
            "/me/dashboard",
            post(dashboard::method_not_implemented).patch(dashboard::method_not_implemented),
        );

    let dashboard_routes = Router::new()
        .route("/me/dashboard", get(dashboard::dashboard))
        .route("/admin/dashboard", get(dashboard::admin_dashboard))
        // 管理端大盘（真实聚合 + Redis 热点缓存）
        .route("/admin/overview", get(stats::admin_overview))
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
            "/admin/documents/embeddings/backfill",
            post(knowledge::backfill_embeddings),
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
            "/admin/documents/{document_id}/embeddings",
            post(knowledge::embed_document),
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
        // 轻量未读数：WS 重连对账用，不拉列表
        .route(
            "/notifications/unread-count",
            get(notification::unread_count),
        )
        .route(
            "/notifications/{id}/read",
            post(notification::mark_notification_read),
        )
        // 全员广播：写通知流 + WebSocket 实时推送（仅管理员，权限在 application 层）
        .route(
            "/admin/notifications/broadcast",
            post(realtime::broadcast_notification),
        )
        // 站点管理配置：仅管理员可写
        .route("/admin/site/config", put(site::put_config))
        // 壁纸库：上传 / 删除（仅管理员，权限在 handler 内校验）
        .route("/admin/site/wallpapers", post(site::upload_wallpaper))
        .route(
            "/admin/site/wallpapers/{id}",
            delete(site::delete_wallpaper),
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
        .merge(chat_routes(state.clone()))
        .merge(user_manage_routes(state.clone()))
        .merge(content_routes(state.clone()))
        .merge(ai_routes(state.clone()))
        .merge(report_routes(state.clone()))
        .merge(monitor_routes(state.clone()))
        .merge(api_key_routes(state.clone()))
        .merge(prompt_routes(state.clone()))
        .merge(ops_routes(state.clone()));

    Router::new()
        .nest("/api/v1", api)
        .fallback(not_found)
        .layer(axum::middleware::from_fn(request_id))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        // extractor 层默认限制 2MB，会先把 multipart/bytes 在 2MiB 处掐掉（D-07），
        // 必须与 RequestBodyLimitLayer 同步放宽到配置值，上传 10MB 文件才通。
        .layer(axum::extract::DefaultBodyLimit::max(body_limit))
        .layer(RequestBodyLimitLayer::new(body_limit))
        .layer(axum::middleware::from_fn(map_payload_too_large))
        .with_state(state)
}

/// 内容路由：资讯文章与简历审核。管理员全站；教师可读可审核（权限在 application 层收窄）。
#[allow(clippy::needless_pass_by_value)]
fn content_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/admin/articles",
            get(article::list_articles).post(article::create_article),
        )
        .route("/admin/articles/stats", get(article::article_stats))
        .route(
            "/admin/articles/{id}",
            get(article::get_article)
                .put(article::update_article)
                .delete(article::delete_article),
        )
        .route(
            "/admin/articles/{id}/publish",
            post(article::publish_article),
        )
        .route(
            "/admin/articles/{id}/offline",
            post(article::offline_article),
        )
        .route("/admin/resumes", get(resume::list_resumes))
        .route("/admin/resumes/stats", get(resume::resume_stats))
        .route("/admin/resumes/{id}", get(resume::get_resume))
        .route(
            "/admin/resumes/{id}/download",
            get(resume::download_resume_file),
        )
        .route("/admin/resumes/{id}/reviews", get(resume::list_reviews))
        .route("/admin/resumes/{id}/review", post(resume::review_resume))
        // 教师端：同一组 handler，服务层按角色收窄（教师只能改自己创建的文章）
        .route(
            "/teacher/articles",
            get(article::list_articles).post(article::create_article),
        )
        .route("/teacher/articles/stats", get(article::article_stats))
        .route(
            "/teacher/articles/{id}",
            get(article::get_article)
                .put(article::update_article)
                .delete(article::delete_article),
        )
        .route(
            "/teacher/articles/{id}/publish",
            post(article::publish_article),
        )
        .route(
            "/teacher/articles/{id}/offline",
            post(article::offline_article),
        )
        // 学生端资讯中心：登录即可读（服务层强制只出 published）
        .route("/articles", get(article::list_published_articles))
        .route("/articles/{id}", get(article::get_article))
        .route("/articles/{id}/read", post(article::record_article_view))
        .route("/teacher/resumes", get(resume::list_resumes))
        .route("/teacher/resumes/stats", get(resume::resume_stats))
        .route("/teacher/resumes/{id}", get(resume::get_resume))
        .route(
            "/teacher/resumes/{id}/download",
            get(resume::download_resume_file),
        )
        .route("/teacher/resumes/{id}/reviews", get(resume::list_reviews))
        .route("/teacher/resumes/{id}/review", post(resume::review_resume))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// AI 对话路由：会话管理与 SSE 流式问答（登录即可用，会话按用户隔离）。
#[allow(clippy::needless_pass_by_value)]
fn ai_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/ai/sessions",
            get(assistant::list_sessions)
                .post(assistant::create_session)
                .delete(assistant::clear_sessions),
        )
        .route(
            "/ai/sessions/{id}",
            get(assistant::get_session).delete(assistant::delete_session),
        )
        .route("/ai/chat/stream", post(assistant::chat_stream))
        // 首页候选问题推荐（LLM 个性化 + 模板兜底；?refresh=1 跳过缓存）
        .route("/ai/suggestions", get(assistant::suggestions))
        .route("/ai/feedback", post(assistant::submit_feedback))
        // 待确认动作：确认后真实创建投递（见 assistant::confirm_action）
        .route("/ai/confirm", post(assistant::confirm_action))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 分析报告路由：生成与查询，仅管理员。
#[allow(clippy::needless_pass_by_value)]
fn report_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/admin/reports", get(report::admin_list_reports))
        .route("/admin/reports/stats", get(report::admin_report_stats))
        .route(
            "/admin/reports/scope-options",
            get(report::admin_scope_options),
        )
        // 静态段先注册，语义更直观（axum 本身也按静态优先匹配）
        .route(
            "/admin/reports/generate",
            post(report::admin_generate_report),
        )
        .route(
            "/admin/reports/{id}",
            get(report::admin_get_report).delete(report::admin_delete_report),
        )
        // AI 分析报告教师端：同一组服务调用，服务层把可见范围与聚合口径收窄到本人指导的学生
        .route("/teacher/reports", get(report::list_reports))
        .route("/teacher/reports/stats", get(report::report_stats))
        .route("/teacher/reports/scope-options", get(report::scope_options))
        .route("/teacher/reports/generate", post(report::generate_report))
        .route(
            "/teacher/reports/{id}",
            get(report::get_report).delete(report::delete_report),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 智能体监控路由：查询 `agent_runs` + 管理员清理，仅管理员。
#[allow(clippy::needless_pass_by_value)]
fn monitor_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/admin/agent-runs",
            get(monitor::list_agent_runs).delete(monitor::clear_agent_runs),
        )
        .route("/admin/agent-runs/stats", get(monitor::agent_run_stats))
        // AI 效果评估：全站反馈聚合（满意率/趋势/差评原因）
        .route(
            "/admin/feedback/stats",
            get(assistant::admin_feedback_stats),
        )
        .route(
            "/admin/agent-runs/{id}",
            get(monitor::get_agent_run).delete(monitor::delete_agent_run),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// API Key 管理路由：密钥 CRUD + 余额刷新 + 变动日志，仅管理员。
#[allow(clippy::needless_pass_by_value)]
fn api_key_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/admin/api-keys",
            get(api_key::list_api_keys).post(api_key::create_api_key),
        )
        .route("/admin/api-keys/slots", get(api_key::list_key_slots))
        .route(
            "/admin/api-keys/balance-logs",
            get(api_key::list_balance_logs).delete(api_key::clear_balance_logs),
        )
        .route(
            "/admin/api-keys/balance-logs/{id}",
            axum::routing::delete(api_key::delete_balance_log),
        )
        .route(
            "/admin/api-keys/internal-token",
            get(api_key::internal_token_info),
        )
        .route(
            "/admin/api-keys/{id}",
            axum::routing::patch(api_key::update_api_key).delete(api_key::delete_api_key),
        )
        .route("/admin/api-keys/{id}/secret", get(api_key::reveal_api_key))
        .route(
            "/admin/api-keys/{id}/refresh",
            post(api_key::refresh_api_key),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 提示词库路由：管理端在线编辑 system prompt 片段，仅管理员。
#[allow(clippy::needless_pass_by_value)]
fn prompt_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(
            "/admin/prompts",
            get(prompt::list_prompts).post(prompt::create_prompt),
        )
        .route(
            "/admin/prompts/{id}",
            axum::routing::patch(prompt::update_prompt).delete(prompt::delete_prompt),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 平台运维路由：健康探针、缓存管理、系统信息，仅管理员。
#[allow(clippy::needless_pass_by_value)]
fn ops_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/admin/health", get(ops::admin_health))
        .route(
            "/admin/cache/keys",
            get(ops::list_cache_keys).delete(ops::purge_cache_keys),
        )
        .route("/admin/system/info", get(ops::system_info))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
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
        // 公司头像上传（教师 / 管理员，权限在 handler 内校验）
        .route("/admin/company-logos", post(job::upload_company_logo))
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
        // 招聘流转：投递列表 / 状态推进 / 面试与 Offer（仅管理员，权限在 application 层校验）
        .route("/admin/applications", get(job_flow::list_applications))
        .route("/admin/applications/summary", get(job_flow::flow_summary))
        .route(
            "/admin/applications/{id}/status",
            patch(job_flow::update_application_status),
        )
        .route("/admin/interviews", get(job_flow::list_interviews))
        // 处理学生改期申请（教师 / 管理员，教师只能处理本人职位的面试）
        .route(
            "/admin/interviews/{id}/reschedule",
            patch(job_flow::resolve_interview_reschedule),
        )
        .route("/admin/offers", get(job_flow::list_offers))
        // 教师端：同一组 handler，服务层按角色把范围收窄到「本人发布的职位」
        .route("/teacher/applications", get(job_flow::list_applications))
        .route("/teacher/applications/summary", get(job_flow::flow_summary))
        .route(
            "/teacher/applications/{id}/status",
            patch(job_flow::update_application_status),
        )
        .route("/teacher/interviews", get(job_flow::list_interviews))
        .route(
            "/teacher/interviews/{id}/reschedule",
            patch(job_flow::resolve_interview_reschedule),
        )
        .route("/teacher/offers", get(job_flow::list_offers))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_guard,
        ))
        .with_state(state)
}

/// 师生咨询路由：学生看「我咨询的老师」、教师看「咨询我的学生」。
///
/// 角色准入与参与者隔离都在 application 层：非参与者查详情一律 404（不泄露会话存在性）。
#[allow(clippy::needless_pass_by_value)]
fn chat_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/chat/teachers", get(consultation::list_teachers))
        .route(
            "/chat/sessions",
            get(consultation::list_sessions).post(consultation::create_session),
        )
        .route("/chat/sessions/{id}", get(consultation::get_session))
        .route(
            "/chat/sessions/{id}/close",
            post(consultation::close_session),
        )
        .route("/chat/messages", post(consultation::send_message))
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
        .route("/institutions", get(institution::list_institutions))
        .route("/institutions/{id}", get(institution::get_institution))
        .route(
            "/institutions/{id}/favorite",
            post(institution::toggle_favorite),
        )
        .route(
            "/majors/{id}/admissions",
            get(institution::list_major_admissions),
        )
        .route("/me/study-targets", get(institution::list_favorites))
        // 静态段先注册，避免被 {id} 吞掉
        .route(
            "/admin/institutions/stats",
            get(institution::institution_admin_stats),
        )
        .route("/admin/institutions", post(institution::create_institution))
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
            axum::routing::put(institution::update_major).delete(institution::delete_major),
        )
        .route(
            "/admin/majors/{id}/admissions",
            axum::routing::put(institution::replace_major_admissions),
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
        // 学生名单：账号 + 学生档案的只读视图（学生页）
        .route("/admin/students", get(user_manage::list_students))
        .route("/admin/teachers", get(user_manage::list_teachers))
        .route(
            "/admin/students/{user_id}",
            get(user_manage::student_detail),
        )
        .route(
            "/admin/students/{user_id}/advisor",
            axum::routing::put(user_manage::assign_advisor),
        )
        .route(
            "/admin/classes/advisor",
            axum::routing::put(user_manage::assign_class_advisor),
        )
        .route(
            "/admin/students/{user_id}/notify",
            post(user_manage::notify_student),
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

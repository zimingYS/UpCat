//! AI 分析报告 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET    /admin/reports`             列表（关键词 / 状态 / 类型 / 分页）
//! - `GET    /admin/reports/stats`       看板统计
//! - `GET    /admin/reports/{id}`        详情（含 Markdown 正文与指标快照）
//! - `POST   /admin/reports/generate`    生成报告
//! - `DELETE /admin/reports/{id}`        删除
//!
//! 生成接口是同步的：当前 `rule` 引擎只做聚合 + 模板渲染，毫秒级返回。
//! 接入大模型后同一接口改为「创建任务 + 轮询」，返回结构与状态枚举已预留。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::report::{ReportDraft, ReportFilter, ReportRecord, ScopeOptions};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::infrastructure::cache::KEY_ADMIN_OVERVIEW;
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct ReportDto {
    pub id: Uuid,
    pub title: String,
    pub kind: String,
    pub scope: String,
    pub scope_value: Option<String>,
    pub status: String,
    /// `rule` / `llm`
    pub engine: String,
    pub summary: String,
    /// Markdown 正文
    pub content: String,
    /// 生成时的聚合指标快照
    pub metrics: Value,
    pub error: Option<String>,
    /// 生成者 user_id
    pub generated_by: Option<Uuid>,
    /// 生成者显示名（详情徽章「XX 生成」）
    pub generated_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct ReportListDto {
    pub items: Vec<ReportDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct ReportStatsDto {
    pub total: i64,
    pub done: i64,
    pub running: i64,
    pub failed: i64,
}

#[derive(Deserialize)]
pub struct ReportListQuery {
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub kind: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
pub struct GenerateBody {
    pub title: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub scope_value: Option<String>,
    /// 生成引擎：`rule`（默认，确定性模板）/ `llm`（模型组织语言，不可用时自动降级）。
    #[serde(default)]
    pub engine: Option<String>,
}

fn to_dto(record: ReportRecord) -> ReportDto {
    ReportDto {
        id: record.id,
        title: record.title,
        kind: record.kind,
        scope: record.scope,
        scope_value: record.scope_value,
        status: record.status,
        engine: record.engine,
        summary: record.summary,
        content: record.content,
        metrics: record.metrics,
        error: record.error,
        generated_by: record.generated_by,
        generated_by_name: record.generated_by_name,
        created_at: record.created_at,
        finished_at: record.finished_at,
    }
}

// ---- handler ----

/// 管理端专用守卫：admin 路由只放行管理员。
/// 教师走 `/teacher/reports`（服务层会自动把可见范围与聚合口径收窄到本人指导的学生），
/// 避免教师借 admin 端点读到全量报告。
async fn require_admin_actor(
    context: &AuthContext,
    request_id: &RequestId,
) -> Result<(), ApiError> {
    if !context.user.is_admin() {
        tracing::warn!(user_id = %context.user.user_id, "report admin endpoint denied");
        return Err(
            AppError::forbidden("仅管理员可访问管理端报告接口").into_api(request_id.clone())
        );
    }
    Ok(())
}

pub async fn list_reports(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ReportListQuery>,
) -> Result<Json<ApiResponse<ReportListDto>>, ApiError> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(10).clamp(1, 100);
    let filter = ReportFilter {
        keyword: query.keyword.filter(|k| !k.trim().is_empty()),
        status: query.status.filter(|s| !s.trim().is_empty()),
        kind: query.kind.filter(|k| !k.trim().is_empty()),
        // 生成者过滤由服务层按角色注入（教师只看自己生成的报告）
        generated_by: None,
        page,
        page_size,
    };
    let (items, total) = state
        .report
        .list(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ReportListDto {
            items: items.into_iter().map(to_dto).collect(),
            total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn report_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ReportStatsDto>>, ApiError> {
    let stats = state
        .report
        .stats(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ReportStatsDto {
            total: stats.total,
            done: stats.done,
            running: stats.running,
            failed: stats.failed,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ReportDto>>, ApiError> {
    let record = state
        .report
        .get(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "请求成功",
    )))
}

/// 生成报告时可选的统计范围（年级 / 班级 / 专业 + 各口径学生数）。
pub async fn scope_options(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ScopeOptions>>, ApiError> {
    let options = state
        .report
        .scope_options(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(options, &request_id, "请求成功")))
}

/// 生成报告。生成后**主动失效大盘缓存**：报告数字与大盘同源，避免两处显示不一致。
pub async fn generate_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<GenerateBody>,
) -> Result<(StatusCode, Json<ApiResponse<ReportDto>>), ApiError> {
    let draft = ReportDraft {
        title: body.title,
        kind: body.kind.unwrap_or_else(|| "employment".to_string()),
        scope: body.scope.unwrap_or_else(|| "platform".to_string()),
        scope_value: body.scope_value,
        engine: body.engine,
    };
    let record = state
        .report
        .generate(&context.user, draft)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    state.cache.del(&[KEY_ADMIN_OVERVIEW]).await;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(
            to_dto(record),
            &request_id,
            "报告已生成",
        )),
    ))
}

pub async fn delete_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .report
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

// ---- 管理端专用包装 handler ----
//
// admin 端点与教师端点共用下方同一套服务调用，但 `/admin/reports*` 必须先过管理员守卫，
// 防止教师借管理端路由读到全量报告；教师路由的可见范围与聚合口径由服务层收窄。

pub async fn admin_list_reports(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ReportListQuery>,
) -> Result<Json<ApiResponse<ReportListDto>>, ApiError> {
    require_admin_actor(&context, &request_id).await?;
    list_reports(State(state), Extension(request_id), context, Query(query)).await
}

pub async fn admin_report_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ReportStatsDto>>, ApiError> {
    require_admin_actor(&context, &request_id).await?;
    report_stats(State(state), Extension(request_id), context).await
}

pub async fn admin_scope_options(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ScopeOptions>>, ApiError> {
    require_admin_actor(&context, &request_id).await?;
    scope_options(State(state), Extension(request_id), context).await
}

pub async fn admin_get_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ReportDto>>, ApiError> {
    require_admin_actor(&context, &request_id).await?;
    get_report(State(state), Extension(request_id), context, Path(id)).await
}

pub async fn admin_generate_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<GenerateBody>,
) -> Result<(StatusCode, Json<ApiResponse<ReportDto>>), ApiError> {
    require_admin_actor(&context, &request_id).await?;
    generate_report(State(state), Extension(request_id), context, Json(body)).await
}

pub async fn admin_delete_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    require_admin_actor(&context, &request_id).await?;
    delete_report(State(state), Extension(request_id), context, Path(id)).await
}

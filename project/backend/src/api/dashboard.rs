//! 首页聚合 API：`GET /api/v1/me/dashboard` 与 `GET /api/v1/admin/dashboard`。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；聚合逻辑在 `application`/`domain`。
//! 身份一律取自认证上下文，**不读取**查询参数中的身份字段。

use axum::Json;
use axum::extract::{Extension, Query, Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::api::auth_middleware::AuthContext;
use crate::application::dashboard::DashboardView;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct DashboardQuery {
    pub date: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DashboardProfileDto {
    pub display_name: Option<String>,
    pub school_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DashboardDataDto {
    pub profile: DashboardProfileDto,
    pub unread_announcement_count: i64,
    pub recent_announcements: Vec<serde_json::Value>,
    /// 学生看板聚合（个人看板页）。
    pub board: BoardDto,
}

/// 个人看板聚合 DTO（字段与设计图卡片一一对应；空值由前端渲染空态）。
#[derive(Debug, Serialize)]
pub struct BoardDto {
    pub targets_total: i64,
    pub targets_preparing: i64,
    pub targets_done: i64,
    pub checkin_days: i64,
    /// 模考分数点 `{date: "YYYY-MM-DD", score}`（升序）。
    pub mock_scores: Vec<serde_json::Value>,
    pub applications_total: i64,
    /// `(status 原值, 数量)`，前端映射中文文案。
    pub apps_by_status: Vec<(String, i64)>,
    pub interviews_total: i64,
    pub upcoming_interviews: Vec<InterviewTodoDto>,
    pub offers_total: i64,
    pub offers_pending_count: i64,
    pub offers_pending: Vec<OfferTodoDto>,
    /// 最近一次霍兰德测评；未测评 `None`。
    pub holland: Option<HollandDto>,
    /// 当前规划；无规划 `None`。
    pub plan: Option<PlanSummaryDto>,
}

#[derive(Debug, Serialize)]
pub struct InterviewTodoDto {
    pub id: uuid::Uuid,
    pub round: i32,
    pub mode: String,
    pub scheduled_at: Option<String>,
    pub job_title: Option<String>,
    pub company: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OfferTodoDto {
    pub id: uuid::Uuid,
    pub position: String,
    pub salary: Option<String>,
    pub expires_at: Option<String>,
    pub company: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HollandDto {
    pub code: String,
    pub scores: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct PlanSummaryDto {
    pub id: uuid::Uuid,
    pub title: String,
    pub version: i32,
    /// 0-100；打卡天数 ÷ 规划总周数。
    pub progress: i32,
    pub phase_title: Option<String>,
}

fn parse_date_param(
    raw: Option<&str>,
    request_id: &RequestId,
) -> Result<Option<NaiveDate>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| {
                AppError::Validation {
                    message: "日期格式非法，应为 YYYY-MM-DD".to_string(),
                    details: Some(serde_json::json!({ "field": "date" })),
                }
                .into_api(request_id.clone())
            }),
    }
}

/// 查询串校验：仅校验 `date`（未知参数忽略）；供前置中间件在**鉴权前** fail-fast 400。
pub fn validate_query(query: Option<&str>) -> Result<(), AppError> {
    let Some(query) = query else {
        return Ok(());
    };
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key == "date" {
            NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| AppError::Validation {
                message: "日期格式非法，应为 YYYY-MM-DD".to_string(),
                details: Some(serde_json::json!({ "field": "date" })),
            })?;
        }
    }
    Ok(())
}

/// 首页聚合路由前置校验中间件：非法 `date` 在**鉴权前**返回 400（fail fast）。
pub async fn validate_dashboard_query(request: Request, next: Next) -> Response {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_else(RequestId::generate);
    match validate_query(request.uri().query()) {
        Ok(()) => next.run(request).await,
        Err(err) => err.into_api(request_id).into_response(),
    }
}

/// `POST`/`PATCH /api/v1/me/dashboard`：本轮仅提供只读聚合，其他方法显式返回 404。
pub async fn method_not_implemented(Extension(request_id): Extension<RequestId>) -> ApiError {
    AppError::not_found("接口不存在").into_api(request_id)
}

/// `GET /api/v1/me/dashboard`
pub async fn dashboard(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<DashboardQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<DashboardDataDto>>, ApiError> {
    let _date = parse_date_param(query.date.as_deref(), &request_id)?;
    let today = chrono::Local::now().date_naive();
    match state
        .dashboard
        .load(&context.user, context.profile.as_ref(), today)
        .await
    {
        Ok(view) => Ok(Json(ApiResponse::ok(
            to_dashboard_dto(view),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_dashboard_dto(view: DashboardView) -> DashboardDataDto {
    let board = view.board;
    DashboardDataDto {
        profile: DashboardProfileDto {
            display_name: view.profile.display_name,
            school_name: view.profile.school_name,
        },
        unread_announcement_count: 0,
        recent_announcements: Vec::new(),
        board: BoardDto {
            targets_total: board.targets_total,
            targets_preparing: board.targets_preparing,
            targets_done: board.targets_done,
            checkin_days: board.checkin_days,
            mock_scores: board
                .mock_scores
                .iter()
                .map(|point| {
                    serde_json::json!({ "date": point.log_date.to_string(), "score": point.score })
                })
                .collect(),
            applications_total: board.applications_total,
            apps_by_status: board.apps_by_status,
            interviews_total: board.interviews_total,
            upcoming_interviews: board
                .upcoming_interviews
                .iter()
                .map(|item| InterviewTodoDto {
                    id: item.id,
                    round: item.round,
                    mode: item.mode.clone(),
                    scheduled_at: item.scheduled_at.map(|time| time.to_rfc3339()),
                    job_title: item.job_title.clone(),
                    company: item.company.clone(),
                })
                .collect(),
            offers_total: board.offers_total,
            offers_pending_count: board.offers_pending.len() as i64,
            offers_pending: board
                .offers_pending
                .iter()
                .map(|item| OfferTodoDto {
                    id: item.id,
                    position: item.position.clone(),
                    salary: item.salary.clone(),
                    expires_at: item.expires_at.map(|time| time.to_rfc3339()),
                    company: item.company.clone(),
                })
                .collect(),
            holland: board.holland.map(|item| HollandDto {
                code: item.code,
                scores: item.scores,
                created_at: item.created_at.to_rfc3339(),
            }),
            plan: board.current_plan.map(|item| PlanSummaryDto {
                id: item.id,
                title: item.title,
                version: item.version,
                progress: item.progress,
                phase_title: item.phase_title,
            }),
        },
    }
}

// ============================================================
// 管理员工作台：`GET /api/v1/admin/dashboard`
// ============================================================

#[derive(Debug, Serialize)]
pub struct AdminStatCardDto {
    pub doc_total: i64,
    pub chunk_count: i64,
    pub pending_review: i64,
    pub qa_count: i64,
}

#[derive(Debug, Serialize)]
pub struct AdminRecentDocDto {
    pub id: String,
    pub title: String,
    pub publish_status: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct AdminDashboardDto {
    pub stats: AdminStatCardDto,
    pub recent_documents: Vec<AdminRecentDocDto>,
}

/// `GET /api/v1/admin/dashboard`
pub async fn admin_dashboard(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<AdminDashboardDto>>, ApiError> {
    if !context.user.is_admin() {
        return Err(AppError::forbidden("仅管理员可访问").into_api(request_id));
    }
    let pool = state.db.as_ref().ok_or_else(|| {
        AppError::service_unavailable("数据库不可用").into_api(request_id.clone())
    })?;

    let stats: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT \
            (SELECT count(*) FROM documents), \
            (SELECT count(*) FROM document_chunks WHERE superseded_at IS NULL), \
            (SELECT count(*) FROM documents WHERE publish_status = 'pending_review'), \
            (SELECT COALESCE(sum(message_count), 0)::bigint FROM chat_sessions)",
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::service_unavailable(&e.to_string()).into_api(request_id.clone()))?;

    let recent_docs =
        sqlx::query_as::<_, (uuid::Uuid, String, String, chrono::DateTime<chrono::Utc>)>(
            "SELECT id, title, publish_status, created_at FROM documents ORDER BY created_at DESC LIMIT 5",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::service_unavailable(&e.to_string()).into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        AdminDashboardDto {
            stats: AdminStatCardDto {
                doc_total: stats.0,
                chunk_count: stats.1,
                pending_review: stats.2,
                qa_count: stats.3,
            },
            recent_documents: recent_docs
                .into_iter()
                .map(
                    |(id, title, publish_status, created_at)| AdminRecentDocDto {
                        id: id.to_string(),
                        title,
                        publish_status,
                        created_at: created_at.to_rfc3339(),
                    },
                )
                .collect(),
        },
        &request_id,
        "请求成功",
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn invalid_date_maps_to_400() {
        for query in ["date=2026-13-99", "date=abc"] {
            let err = validate_query(Some(query)).unwrap_err();
            assert_eq!(err.status_code(), StatusCode::BAD_REQUEST, "query={query}");
            assert_eq!(err.error_code(), crate::error::ErrorCode::ValidationError);
            assert_eq!(err.details().unwrap()["field"], "date");
        }
    }

    #[test]
    fn valid_or_unknown_query_passes() {
        assert!(validate_query(None).is_ok());
        assert!(validate_query(Some("date=2026-10-26")).is_ok());
        assert!(validate_query(Some("unknown=whatever")).is_ok());
    }
}

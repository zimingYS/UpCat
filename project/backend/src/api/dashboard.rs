//! 首页聚合 API：`GET /api/v1/me/dashboard`。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；聚合逻辑在 `application`/`domain`。
//! `today_schedule` **复用**课表元素 DTO（`api::schedule::CourseItemDto`），避免字段漂移。
//! 身份一律取自认证上下文，**不读取**查询参数中的身份字段。

use axum::Json;
use axum::extract::{Extension, Query, Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::api::auth_middleware::AuthContext;
use crate::api::schedule::{CourseItemDto, to_course_item, today_local};
use crate::application::dashboard::DashboardView;
use crate::domain::schedule::parse_iso_date;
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
pub struct TodoSummaryDto {
    pub incomplete_checklist_items: i64,
}

#[derive(Debug, Serialize)]
pub struct RepairSummaryDto {
    pub submitted: i64,
    pub processing: i64,
    pub pending_confirmation: i64,
}

#[derive(Debug, Serialize)]
pub struct DashboardDataDto {
    pub profile: DashboardProfileDto,
    pub today_schedule: Vec<CourseItemDto>,
    /// 未实现模块占位：个人清单（`api.md` §3.3），固定 `0`。
    pub todo_summary: TodoSummaryDto,
    pub repair_summary: RepairSummaryDto,
    /// 未实现模块占位：公告未读数量（`api.md` §3.3），固定 `0`。
    pub unread_announcement_count: i64,
    /// 未实现模块占位：最近公告（`api.md` §3.3），固定空数组。
    pub recent_announcements: Vec<serde_json::Value>,
}

fn parse_date_param(
    raw: Option<&str>,
    request_id: &RequestId,
) -> Result<Option<NaiveDate>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => parse_iso_date(value).map(Some).map_err(|err| {
            AppError::Validation {
                message: err.message(),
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
            parse_iso_date(value).map_err(|err| AppError::Validation {
                message: err.message(),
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

/// `POST`/`PATCH /api/v1/me/dashboard`：本轮仅提供只读聚合，其他方法显式返回 404
/// （置于公开层，避免被鉴权层拦成 401）。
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
    let date = parse_date_param(query.date.as_deref(), &request_id)?.unwrap_or_else(today_local);
    match state
        .dashboard
        .load(&context.user, context.profile.as_ref(), date)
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
    DashboardDataDto {
        profile: DashboardProfileDto {
            display_name: view.profile.display_name,
            school_name: view.profile.school_name,
        },
        today_schedule: view
            .today_schedule
            .into_iter()
            .map(to_course_item)
            .collect(),
        todo_summary: TodoSummaryDto {
            incomplete_checklist_items: 0,
        },
        repair_summary: RepairSummaryDto {
            submitted: view.repair_summary.submitted,
            processing: view.repair_summary.processing,
            pending_confirmation: view.repair_summary.pending_confirmation,
        },
        unread_announcement_count: 0,
        recent_announcements: Vec::new(),
    }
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
        // 未知参数忽略：前端多余参数不应导致失败。
        assert!(validate_query(Some("unknown=whatever")).is_ok());
    }
}

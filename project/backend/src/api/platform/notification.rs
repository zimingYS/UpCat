//! 通知 API：列表查询与标记已读。
//!
//! 薄 Handler 约定：只做参数解析/校验、调用用例与 DTO 转换；身份一律取自 `AuthContext`。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::notification::{NotificationFilter, NotificationItem};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

/// `GET /notifications` 查询参数。
#[derive(Debug, Deserialize)]
pub struct NotificationListQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub r#type: Option<String>,
    pub is_read: Option<bool>,
}

/// 单条通知 DTO（不含 `user_id`，不暴露给前端）。
#[derive(Debug, Serialize)]
pub struct NotificationDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub r#type: String,
    pub title: String,
    pub content: String,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
    pub link: Option<String>,
}

/// 通知列表 DTO（含分页列表、总数与未读数）。
#[derive(Debug, Serialize)]
pub struct NotificationListDto {
    pub list: Vec<NotificationDto>,
    pub total: i64,
    pub unread_count: i64,
}

/// 未读数 DTO（WS 重连对账 / 顶栏角标）。
#[derive(Debug, Serialize)]
pub struct UnreadCountDto {
    pub count: i64,
}

/// 分页归一化：`page` 默认 1，`page_size` 默认 20、上限 100。
fn normalize_page(page: Option<u32>, page_size: Option<u32>) -> Result<(u32, u32), AppError> {
    const MAX_PAGE_SIZE: u32 = 100;
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(20);
    if page == 0 {
        return Err(AppError::Validation {
            message: "参数 page 不合法：必须 ≥ 1".to_string(),
            details: Some(serde_json::json!({ "field": "page" })),
        });
    }
    if page_size == 0 || page_size > MAX_PAGE_SIZE {
        return Err(AppError::Validation {
            message: "参数 page_size 不合法：必须在 1..=100".to_string(),
            details: Some(serde_json::json!({ "field": "page_size" })),
        });
    }
    Ok((page, page_size))
}

fn to_dto(item: NotificationItem) -> NotificationDto {
    NotificationDto {
        id: item.id,
        r#type: item.r#type,
        title: item.title,
        content: item.content,
        is_read: item.is_read,
        created_at: item.created_at,
        link: item.link,
    }
}

/// `GET /notifications`
pub async fn list_notifications(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<NotificationListQuery>,
) -> Result<Json<ApiResponse<NotificationListDto>>, ApiError> {
    let (page, page_size) = normalize_page(query.page, query.page_size)
        .map_err(|err| err.into_api(request_id.clone()))?;
    let filter = NotificationFilter {
        r#type: query.r#type,
        is_read: query.is_read,
        page,
        page_size,
    };
    match state.notification.list(&context.user, filter).await {
        Ok(result) => Ok(Json(ApiResponse::ok(
            NotificationListDto {
                list: result.list.into_iter().map(to_dto).collect(),
                total: result.total,
                unread_count: result.unread_count,
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /notifications/unread-count`
///
/// 只返回一个数字：WS 每次重连都调一次做对账，比拉整页列表便宜。
pub async fn unread_count(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<UnreadCountDto>>, ApiError> {
    match state.notification.unread_count(&context.user).await {
        Ok(count) => Ok(Json(ApiResponse::ok(
            UnreadCountDto { count },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /notifications/{id}/read`
pub async fn mark_notification_read(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    match state.notification.mark_read(id, &context.user).await {
        Ok(()) => Ok(Json(ApiResponse::ok((), &request_id, "操作成功"))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

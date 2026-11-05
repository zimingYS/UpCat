//! 通知公告 API：列表、详情、发布者、标记已读。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；学校隔离在 `application`。
//! 身份与学校范围一律取自 `AuthContext`，**不读取**请求参数中的身份字段。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::notice::{NoticeFilter, NoticeItem};
use crate::domain::repair::Page;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct NoticeListQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub keyword: Option<String>,
    pub publisher: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NoticeItemDto {
    pub id: Uuid,
    pub title: String,
    pub publisher: String,
    pub publish_time: Option<DateTime<Utc>>,
    pub valid_from: Option<NaiveDate>,
    pub valid_to: Option<NaiveDate>,
    pub status: String,
    pub is_read: bool,
    pub content: String,
    pub read_count: i64,
}

#[derive(Debug, Serialize)]
pub struct NoticeListDto {
    pub list: Vec<NoticeItemDto>,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct PublisherOptionDto {
    pub value: String,
    pub label: String,
}

fn validation_field(field: &'static str, reason: &str) -> AppError {
    AppError::Validation {
        message: format!("参数 {field} 不合法：{reason}"),
        details: Some(serde_json::json!({ "field": field })),
    }
}

/// 分页归一化：`page` 默认 1，`page_size` 默认 20、上限 100。
fn normalize_page(page: Option<u32>, page_size: Option<u32>) -> Result<Page, AppError> {
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(20);
    if page == 0 {
        return Err(validation_field("page", "必须 ≥ 1"));
    }
    if page_size == 0 || page_size > Page::MAX_PAGE_SIZE {
        return Err(validation_field("page_size", "必须在 1..=100"));
    }
    Ok(Page { page, page_size })
}

/// `GET /api/v1/notices`
pub async fn list_notices(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<NoticeListQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<NoticeListDto>>, ApiError> {
    let page = normalize_page(query.page, query.page_size)
        .map_err(|err| err.into_api(request_id.clone()))?;
    let filter = NoticeFilter {
        keyword: query.keyword,
        publisher: query.publisher,
        status: query.status,
    };
    match state.notice.list(&context.user, filter, page).await {
        Ok(result) => Ok(Json(ApiResponse::ok(
            NoticeListDto {
                list: result.items.into_iter().map(to_item_dto).collect(),
                total: result.total,
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/notices/publishers`（静态路由，优先于 `{id}` 匹配）
pub async fn list_publishers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<PublisherOptionDto>>>, ApiError> {
    match state.notice.list_publishers(&context.user).await {
        Ok(publishers) => Ok(Json(ApiResponse::ok(
            publishers
                .into_iter()
                .map(|p| PublisherOptionDto {
                    value: p.value,
                    label: p.label,
                })
                .collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/notices/{id}`
pub async fn get_notice(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<NoticeItemDto>>, ApiError> {
    match state.notice.get(id, &context.user).await {
        Ok(item) => Ok(Json(ApiResponse::ok(
            to_item_dto(item),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/notices/{id}/read`（幂等）
pub async fn mark_notice_read(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    match state.notice.mark_read(id, &context.user).await {
        Ok(()) => Ok(Json(ApiResponse::ok((), &request_id, "操作成功"))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_item_dto(item: NoticeItem) -> NoticeItemDto {
    NoticeItemDto {
        id: item.id,
        title: item.title,
        publisher: item.publisher,
        publish_time: item.publish_time,
        valid_from: item.valid_from,
        valid_to: item.valid_to,
        status: item.status,
        is_read: item.is_read,
        content: item.content,
        read_count: item.read_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_normalization_bounds() {
        assert_eq!(
            normalize_page(None, None).unwrap(),
            Page {
                page: 1,
                page_size: 20
            }
        );
        assert!(normalize_page(Some(0), None).is_err());
        assert!(normalize_page(None, Some(0)).is_err());
        assert!(normalize_page(None, Some(101)).is_err());
        assert!(normalize_page(Some(2), Some(50)).is_ok());
    }
}
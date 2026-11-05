//! 我的申请 API：列表 + 详情（含流程历史）。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；归属隔离在 `application`。
//! 身份一律取自 `AuthContext`，**不读取**请求参数中的身份字段。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::mine::{ApplicationItem, ProcessNode};
use crate::domain::repair::Page;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ApplicationListQuery {
    pub status: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct ApplicationItemDto {
    pub id: Uuid,
    pub r#type: String,
    pub title: String,
    pub status: String,
    pub submitted_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ApplicationListDto {
    pub list: Vec<ApplicationItemDto>,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct ProcessNodeDto {
    pub id: Uuid,
    pub action: String,
    pub operator: String,
    pub time: DateTime<Utc>,
    pub remark: String,
}

#[derive(Debug, Serialize)]
pub struct ApplicationDetailDto {
    pub id: Uuid,
    pub r#type: String,
    pub title: String,
    pub status: String,
    pub submitted_at: DateTime<Utc>,
    pub content: String,
    pub history: Vec<ProcessNodeDto>,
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

/// `GET /api/v1/applications`
pub async fn list_applications(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<ApplicationListQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ApplicationListDto>>, ApiError> {
    let page = normalize_page(query.page, query.page_size)
        .map_err(|err| err.into_api(request_id.clone()))?;
    match state.mine.list(&context.user, query.status, page).await {
        Ok(result) => Ok(Json(ApiResponse::ok(
            ApplicationListDto {
                list: result.items.into_iter().map(to_item_dto).collect(),
                total: result.total,
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/applications/{id}`
pub async fn get_application(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ApplicationDetailDto>>, ApiError> {
    match state.mine.get(id, &context.user).await {
        Ok((detail, history)) => Ok(Json(ApiResponse::ok(
            ApplicationDetailDto {
                id: detail.id,
                r#type: detail.r#type,
                title: detail.title,
                status: detail.status,
                submitted_at: detail.submitted_at,
                content: detail.content,
                history: history.into_iter().map(to_node_dto).collect(),
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_item_dto(item: ApplicationItem) -> ApplicationItemDto {
    ApplicationItemDto {
        id: item.id,
        r#type: item.r#type,
        title: item.title,
        status: item.status,
        submitted_at: item.submitted_at,
    }
}

fn to_node_dto(node: ProcessNode) -> ProcessNodeDto {
    ProcessNodeDto {
        id: node.id,
        action: node.action,
        operator: node.operator,
        time: node.time,
        remark: node.remark,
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
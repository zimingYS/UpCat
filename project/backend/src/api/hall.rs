//! 办事大厅 HTTP handler：`GET /hall/categories`、`GET /hall/items`。
//!
//! 薄 Handler：只做参数解析、调用用例与 DTO 转换；身份与学校范围一律取自 `AuthContext`，
//! **不读取**查询参数中的身份字段。`category`/`keyword` 均为自由文本，无格式约束，不做前置校验。

use axum::Json;
use axum::extract::{Extension, Query, State};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::hall::{HallCategory, HallItem};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct HallItemsQuery {
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub keyword: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HallCategoryDto {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct HallItemDto {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub category: String,
    pub icon: String,
    pub handler_count: i32,
}

/// `GET /api/v1/hall/categories`
pub async fn list_categories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<HallCategoryDto>>>, ApiError> {
    match state.hall.list_categories(&context.user).await {
        Ok(items) => Ok(Json(ApiResponse::ok(
            items.into_iter().map(to_category_dto).collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/hall/items`
pub async fn list_items(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HallItemsQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<HallItemDto>>>, ApiError> {
    match state
        .hall
        .list_items(
            &context.user,
            query.category.as_deref(),
            query.keyword.as_deref(),
        )
        .await
    {
        Ok(items) => Ok(Json(ApiResponse::ok(
            items.into_iter().map(to_item_dto).collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_category_dto(c: HallCategory) -> HallCategoryDto {
    HallCategoryDto {
        key: c.key,
        label: c.label,
    }
}

fn to_item_dto(i: HallItem) -> HallItemDto {
    HallItemDto {
        id: i.id,
        title: i.title,
        description: i.description,
        category: i.category,
        icon: i.icon,
        handler_count: i.handler_count,
    }
}
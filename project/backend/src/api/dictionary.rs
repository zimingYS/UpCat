//! 字典 HTTP handler：只读对已登录开放，写操作仅 system_admin。

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

use axum::extract::Extension;

// ---- DTO ----

#[derive(Serialize)]
pub struct CategoryDto {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    is_system: bool,
    sort_order: i32,
}

#[derive(Serialize)]
pub struct ItemDto {
    id: Uuid,
    category_code: String,
    value: String,
    label: String,
    sort_order: i32,
    is_enabled: bool,
    extra: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct DictBundleDto {
    categories: Vec<CategoryBundleDto>,
}

#[derive(Serialize)]
pub struct CategoryBundleDto {
    code: String,
    name: String,
    items: Vec<ItemDto>,
}

#[derive(Serialize)]
pub struct CategoryListDto {
    items: Vec<CategoryDto>,
}

#[derive(Serialize)]
pub struct ItemListDto {
    items: Vec<ItemDto>,
}

#[derive(Deserialize)]
pub struct CreateCategoryBody {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: Option<i32>,
}

#[derive(Deserialize)]
pub struct CreateItemBody {
    pub category_code: String,
    pub value: String,
    pub label: String,
    pub sort_order: Option<i32>,
    pub extra: Option<serde_json::Value>,
}

#[derive(Deserialize)]
pub struct UpdateItemBody {
    pub label: Option<String>,
    pub sort_order: Option<i32>,
    pub is_enabled: Option<bool>,
    pub extra: Option<serde_json::Value>,
}

fn to_category_dto(c: crate::domain::dictionary::DictCategory) -> CategoryDto {
    CategoryDto {
        id: c.id,
        code: c.code,
        name: c.name,
        description: c.description,
        is_system: c.is_system,
        sort_order: c.sort_order,
    }
}

fn to_item_dto(i: crate::domain::dictionary::DictItem) -> ItemDto {
    ItemDto {
        id: i.id,
        category_code: i.category_code,
        value: i.value,
        label: i.label,
        sort_order: i.sort_order,
        is_enabled: i.is_enabled,
        extra: i.extra,
    }
}

// ---- handler ----

pub async fn list_dicts(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<DictBundleDto>>, ApiError> {
    let bundles = state
        .dictionary
        .list_all()
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let categories = bundles
        .into_iter()
        .map(|(c, items)| CategoryBundleDto {
            code: c.code,
            name: c.name,
            items: items.into_iter().map(to_item_dto).collect(),
        })
        .collect();
    Ok(Json(ApiResponse::ok(
        DictBundleDto { categories },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_dict(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
    Path(code): Path<String>,
) -> Result<Json<ApiResponse<ItemListDto>>, ApiError> {
    let items = state
        .dictionary
        .list_category(&code)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ItemListDto {
            items: items.into_iter().map(to_item_dto).collect(),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn admin_list_categories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<CategoryListDto>>, ApiError> {
    let cats = state
        .dictionary
        .admin_list_categories(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        CategoryListDto {
            items: cats.into_iter().map(to_category_dto).collect(),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn admin_list_items(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(code): Path<String>,
) -> Result<Json<ApiResponse<ItemListDto>>, ApiError> {
    let items = state
        .dictionary
        .admin_list_items(&context.user, &code)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ItemListDto {
            items: items.into_iter().map(to_item_dto).collect(),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn create_category(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateCategoryBody>,
) -> Result<(StatusCode, Json<ApiResponse<CategoryDto>>), ApiError> {
    let cmd = crate::domain::dictionary::CreateCategoryCmd {
        code: body.code,
        name: body.name,
        description: body.description,
        sort_order: body.sort_order.unwrap_or(0),
    };
    let c = state
        .dictionary
        .create_category(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(to_category_dto(c), &request_id, "创建成功")),
    ))
}

pub async fn create_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateItemBody>,
) -> Result<(StatusCode, Json<ApiResponse<ItemDto>>), ApiError> {
    let cmd = crate::domain::dictionary::CreateItemCmd {
        category_code: body.category_code,
        value: body.value,
        label: body.label,
        sort_order: body.sort_order.unwrap_or(0),
        extra: body.extra,
    };
    let i = state
        .dictionary
        .create_item(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(to_item_dto(i), &request_id, "创建成功")),
    ))
}

pub async fn update_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateItemBody>,
) -> Result<Json<ApiResponse<ItemDto>>, ApiError> {
    let cmd = crate::domain::dictionary::UpdateItemCmd {
        label: body.label,
        sort_order: body.sort_order,
        is_enabled: body.is_enabled,
        extra: body.extra,
    };
    let i = state
        .dictionary
        .update_item(&context.user, id, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(to_item_dto(i), &request_id, "更新成功")))
}

pub async fn delete_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .dictionary
        .delete_item(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

#[allow(dead_code)]
fn _ensure_apperror_unused(_e: AppError) {}
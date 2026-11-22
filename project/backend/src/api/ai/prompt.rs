//! 提示词库 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET    /admin/prompts`       列表（含停用项）
//! - `POST   /admin/prompts`       新建
//! - `PATCH  /admin/prompts/{id}`  更新（标题/分类/内容/启用/排序）
//! - `DELETE /admin/prompts/{id}`  删除（基础规则不可删）

use axum::Json;
use axum::extract::{Extension, Path, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::prompt::{NewPrompt, PromptPatch, PromptTemplate};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

#[derive(Serialize)]
pub struct PromptDto {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub category: String,
    pub content: String,
    pub enabled: bool,
    pub sort_order: i32,
    pub updated_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// 字符数：前端展示「约多少字」，也提示是否贴近上限。
    pub chars: usize,
    /// 是否为内置条目（`base` / `intent_*`）：决定前端展示「内置」还是「自定义」。
    pub builtin: bool,
}

#[derive(Deserialize)]
pub struct CreatePromptBody {
    #[serde(default)]
    pub slug: String,
    pub title: String,
    pub category: String,
    pub content: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Deserialize)]
pub struct UpdatePromptBody {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub sort_order: Option<i32>,
}

fn default_enabled() -> bool {
    true
}

fn to_dto(record: PromptTemplate) -> PromptDto {
    let chars = record.content.chars().count();
    let builtin = record.slug == "base" || record.slug.starts_with("intent_");
    PromptDto {
        id: record.id,
        slug: record.slug,
        title: record.title,
        category: record.category,
        content: record.content,
        enabled: record.enabled,
        sort_order: record.sort_order,
        updated_by: record.updated_by,
        created_at: record.created_at,
        updated_at: record.updated_at,
        chars,
        builtin,
    }
}

pub async fn list_prompts(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<PromptDto>>>, ApiError> {
    let items = state
        .prompt
        .list(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items.into_iter().map(to_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

pub async fn create_prompt(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreatePromptBody>,
) -> Result<Json<ApiResponse<PromptDto>>, ApiError> {
    let cmd = NewPrompt {
        slug: body.slug,
        title: body.title,
        category: body.category,
        content: body.content,
        enabled: body.enabled,
        sort_order: body.sort_order,
        updated_by: None,
    };
    let record = state
        .prompt
        .create(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "提示词已创建",
    )))
}

pub async fn update_prompt(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePromptBody>,
) -> Result<Json<ApiResponse<PromptDto>>, ApiError> {
    let patch = PromptPatch {
        title: body.title,
        category: body.category,
        content: body.content,
        enabled: body.enabled,
        sort_order: body.sort_order,
        updated_by: None,
    };
    let record = state
        .prompt
        .update(&context.user, id, patch)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "提示词已保存",
    )))
}

pub async fn delete_prompt(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .prompt
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "提示词已删除")))
}

//! API Key 管理 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET    /admin/api-keys`               列表
//! - `POST   /admin/api-keys`               新建
//! - `PATCH  /admin/api-keys/{id}`          更新
//! - `DELETE /admin/api-keys/{id}`          删除
//! - `POST   /admin/api-keys/{id}/refresh`  刷新余额
//! - `GET    /admin/api-keys/balance-logs`  余额变动日志

use axum::Json;
use axum::extract::{Extension, Path, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::api_key::{ApiKeyPatch, ApiKeyRecord, BalanceLogRecord, NewApiKey};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct ApiKeyDto {
    pub id: Uuid,
    pub provider: String,
    pub masked_key: String,
    pub status: String,
    pub balance: f64,
    pub remark: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct BalanceLogDto {
    pub id: Uuid,
    pub api_key_id: Uuid,
    pub provider: String,
    pub change_type: String,
    pub delta: f64,
    pub balance_after: f64,
    pub remark: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateApiKeyBody {
    pub provider: String,
    pub full_key: String,
    #[serde(default)]
    pub remark: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateApiKeyBody {
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub full_key: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub remark: Option<String>,
}

fn to_dto(record: ApiKeyRecord) -> ApiKeyDto {
    ApiKeyDto {
        id: record.id,
        provider: record.provider,
        masked_key: record.masked_key,
        status: record.status,
        balance: record.balance,
        remark: record.remark,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn to_log_dto(record: BalanceLogRecord) -> BalanceLogDto {
    BalanceLogDto {
        id: record.id,
        api_key_id: record.api_key_id,
        provider: record.provider,
        change_type: record.change_type,
        delta: record.delta,
        balance_after: record.balance_after,
        remark: record.remark,
        created_at: record.created_at,
    }
}

// ---- handler ----

pub async fn list_api_keys(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<ApiKeyDto>>>, ApiError> {
    let items = state
        .api_key
        .list(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items.into_iter().map(to_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

pub async fn create_api_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateApiKeyBody>,
) -> Result<Json<ApiResponse<ApiKeyDto>>, ApiError> {
    let cmd = NewApiKey {
        provider: body.provider,
        full_key: body.full_key,
        remark: body.remark,
    };
    let record = state
        .api_key
        .create(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "API Key 已创建",
    )))
}

pub async fn update_api_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateApiKeyBody>,
) -> Result<Json<ApiResponse<ApiKeyDto>>, ApiError> {
    let patch = ApiKeyPatch {
        provider: body.provider,
        full_key: body.full_key,
        status: body.status,
        remark: body.remark,
    };
    let record = state
        .api_key
        .update(&context.user, id, patch)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "请求成功",
    )))
}

pub async fn delete_api_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .api_key
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "API Key 已删除")))
}

pub async fn refresh_api_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ApiKeyDto>>, ApiError> {
    let record = state
        .api_key
        .refresh_balance(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "余额已刷新",
    )))
}

pub async fn list_balance_logs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<BalanceLogDto>>>, ApiError> {
    let logs = state
        .api_key
        .balance_logs(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        logs.into_iter().map(to_log_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

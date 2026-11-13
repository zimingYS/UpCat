//! API Key 管理 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET    /admin/api-keys`                       列表（只含脱敏值）
//! - `POST   /admin/api-keys`                       新建（立即生效）
//! - `PATCH  /admin/api-keys/{id}`                  更新（可改密钥，立即生效）
//! - `DELETE /admin/api-keys/{id}`                  删除（立即生效）
//! - `GET    /admin/api-keys/{id}/secret`           查看明文（管理员，写审计）
//! - `POST   /admin/api-keys/{id}/refresh`          刷新余额
//! - `GET    /admin/api-keys/balance-logs`          余额变动日志（分页）
//! - `DELETE /admin/api-keys/balance-logs`          清空余额变动日志
//! - `DELETE /admin/api-keys/balance-logs/{id}`     删除单条余额日志

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::config::AppConfig;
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
    /// `None` = 从未查询过（余额不可信，前端显示「未查询」）。
    pub balance_checked_at: Option<DateTime<Utc>>,
    pub remark: Option<String>,
    /// 用途标签（对话 / 向量化 / 联网搜索），与运行时密钥解析同一套规则；
    /// 空 = 与当前运行配置都不匹配，不会被调用。
    pub usages: Vec<&'static str>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 余额刷新结果：`warning` 非空表示本次没查到（供应商无接口/密钥失效/网络异常），
/// 前端据此提示原因，而不是把旧值当成刷新成功。
#[derive(Serialize)]
pub struct RefreshBalanceDto {
    pub key: ApiKeyDto,
    pub warning: Option<String>,
}

/// 内网互信令牌状态（只暴露脱敏值与连通性）。
#[derive(Serialize)]
pub struct InternalTokenDto {
    pub masked: String,
    pub configured: bool,
    pub active: bool,
    pub last_checked_at: DateTime<Utc>,
    pub ai_service_reachable: bool,
}

/// 运行时密钥槽位（对话 / 向量化 / 联网搜索恒定三条，未配置也返回）。
#[derive(Serialize)]
pub struct KeySlotDto {
    /// `llm` / `embedding` / `search`
    pub kind: String,
    /// 对话 / 向量化 / 联网搜索
    pub usage: &'static str,
    /// 期望的供应商名（填 Key 时建议直接用这个）
    pub provider_hint: String,
    /// 该链路当前配置的服务地址（联网搜索为 null）
    pub base_url: Option<String>,
    pub has_key: bool,
    pub provider: Option<String>,
    pub masked_key: Option<String>,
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

#[derive(Serialize)]
pub struct BalanceLogListDto {
    pub items: Vec<BalanceLogDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct ClearBalanceLogsDto {
    pub deleted: u64,
}

/// 明文密钥（仅在管理员显式点击「查看」时单条返回）。
#[derive(Serialize)]
pub struct RevealedKeyDto {
    pub id: Uuid,
    pub provider: String,
    pub key: String,
}

#[derive(Deserialize)]
pub struct BalanceLogsQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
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

fn to_dto(record: ApiKeyRecord, config: &AppConfig) -> ApiKeyDto {
    let usages = crate::application::api_key::usage_labels(
        &record.provider,
        record.remark.as_deref(),
        config,
    );
    ApiKeyDto {
        id: record.id,
        provider: record.provider,
        masked_key: record.masked_key,
        status: record.status,
        balance: record.balance,
        balance_checked_at: record.balance_checked_at,
        remark: record.remark,
        usages,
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
        items
            .into_iter()
            .map(|record| to_dto(record, &state.config))
            .collect(),
        &request_id,
        "请求成功",
    )))
}

fn to_slot_dto(slot: crate::application::api_key::KeySlot) -> KeySlotDto {
    KeySlotDto {
        kind: slot.kind.to_string(),
        usage: slot.usage,
        provider_hint: slot.provider_hint,
        base_url: slot.base_url,
        has_key: slot.has_key,
        provider: slot.provider,
        masked_key: slot.masked_key,
    }
}

/// `GET /admin/api-keys/slots`：三个功能槽位（恒定返回，未配置的槽位也在）。
pub async fn list_key_slots(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<Vec<KeySlotDto>>>, ApiError> {
    let slots = state
        .api_key
        .slots(&state.config)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        slots.into_iter().map(to_slot_dto).collect(),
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
    // 让 AI 服务丢掉旧的密钥缓存（失败不影响保存，Python 侧有 TTL 兜底）
    if let Err(err) = state.ai_service.invalidate_keys().await {
        tracing::warn!(error = %err, "invalidate ai-service key cache failed");
    }
    Ok(Json(ApiResponse::ok(
        to_dto(record, &state.config),
        &request_id,
        "API Key 已创建并立即生效",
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
    if let Err(err) = state.ai_service.invalidate_keys().await {
        tracing::warn!(error = %err, "invalidate ai-service key cache failed");
    }
    Ok(Json(ApiResponse::ok(
        to_dto(record, &state.config),
        &request_id,
        "API Key 已保存并立即生效",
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
    if let Err(err) = state.ai_service.invalidate_keys().await {
        tracing::warn!(error = %err, "invalidate ai-service key cache failed");
    }
    Ok(Json(ApiResponse::ok(
        (),
        &request_id,
        "API Key 已删除，立即生效",
    )))
}

/// `GET /admin/api-keys/{id}/secret`：管理员查看单条密钥明文（写审计）。
pub async fn reveal_api_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<RevealedKeyDto>>, ApiError> {
    let (record, key) = state
        .api_key
        .reveal(&context.user, id, Some(request_id.as_str()))
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        RevealedKeyDto {
            id: record.id,
            provider: record.provider,
            key,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn refresh_api_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<RefreshBalanceDto>>, ApiError> {
    let result = state
        .api_key
        .refresh_balance(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let message = if result.warning.is_some() {
        "余额暂不可查询"
    } else {
        "余额已刷新"
    };
    Ok(Json(ApiResponse::ok(
        RefreshBalanceDto {
            key: to_dto(result.record, &state.config),
            warning: result.warning,
        },
        &request_id,
        message,
    )))
}

/// `GET /admin/api-keys/internal-token`：内网令牌脱敏展示 + AI 服务连通性。
///
/// 之前前端这一块是写死的假数据（`it-****...e8f1`），这里改为读真实配置，
/// 并用一次 `/health` 探活给出「最后校验」时间。
pub async fn internal_token_info(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<InternalTokenDto>>, ApiError> {
    crate::application::api_key::ensure_admin(&context.user)
        .map_err(|e| e.into_api(request_id.clone()))?;
    let token = state.config.internal_token.trim();
    let ai_service_reachable = state.ai_service.health().await.is_ok();
    let dto = InternalTokenDto {
        masked: crate::domain::api_key::mask_key(token),
        configured: !token.is_empty(),
        active: !token.is_empty() && ai_service_reachable,
        last_checked_at: Utc::now(),
        ai_service_reachable,
    };
    Ok(Json(ApiResponse::ok(dto, &request_id, "请求成功")))
}

pub async fn list_balance_logs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<BalanceLogsQuery>,
) -> Result<Json<ApiResponse<BalanceLogListDto>>, ApiError> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(10).clamp(1, 100);
    let (items, total) = state
        .api_key
        .balance_logs(&context.user, page, page_size)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        BalanceLogListDto {
            items: items.into_iter().map(to_log_dto).collect(),
            total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

/// `DELETE /admin/api-keys/balance-logs/{id}`：删除单条余额变动日志。
pub async fn delete_balance_log(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .api_key
        .delete_balance_log(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "余额记录已删除")))
}

/// `DELETE /admin/api-keys/balance-logs`：清空全部余额变动日志。
pub async fn clear_balance_logs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ClearBalanceLogsDto>>, ApiError> {
    let deleted = state
        .api_key
        .clear_balance_logs(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ClearBalanceLogsDto { deleted },
        &request_id,
        "余额记录已清空",
    )))
}

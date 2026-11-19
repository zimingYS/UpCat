//! 职业测评 HTTP handler：`GET/POST /api/v1/me/holland`、`GET /me/holland/scale`。
//!
//! 身份取自认证上下文；分数与 `code` 由服务端按量表（`holland_scale_items`）
//! 权威计算，客户端只提交原始作答，不再传分数。

use axum::Json;
use axum::extract::{Extension, State};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::auth_middleware::AuthContext;
use crate::domain::assessment::{HollandResult, HollandScale};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct HollandDto {
    pub id: String,
    pub code: String,
    pub scores: Value,
    pub answers: Value,
    pub created_at: String,
    /// AI 深度解读；null 表示尚未生成。
    pub ai_report: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitHollandBody {
    /// 原始作答（对象，键为量表题目编号 R1~C4，值 0~4），原样留档。
    pub answers: Value,
}

#[derive(Debug, Serialize)]
pub struct ScaleItemDto {
    pub item_key: String,
    pub dimension: String,
    pub wording: String,
    pub sort_order: i32,
}

#[derive(Debug, Serialize)]
pub struct HollandScaleDto {
    pub name: String,
    pub version: String,
    pub basis: String,
    pub scoring_rule: String,
    pub items: Vec<ScaleItemDto>,
}

fn to_dto(record: HollandResult) -> HollandDto {
    HollandDto {
        id: record.id.to_string(),
        code: record.code,
        scores: record.scores,
        answers: record.answers,
        created_at: record.created_at.to_rfc3339(),
        ai_report: record.ai_report,
    }
}

fn scale_to_dto(scale: HollandScale) -> HollandScaleDto {
    HollandScaleDto {
        name: scale.name,
        version: scale.version,
        basis: scale.basis,
        scoring_rule: scale.scoring_rule,
        items: scale
            .items
            .into_iter()
            .map(|item| ScaleItemDto {
                item_key: item.item_key,
                dimension: item.dimension,
                wording: item.wording,
                sort_order: item.sort_order,
            })
            .collect(),
    }
}

/// `GET /me/holland/scale`：量表全貌（元信息 + 24 题清单），测评页展示题目出处。
pub async fn my_holland_scale(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<HollandScaleDto>>, ApiError> {
    let scale = state
        .assessment
        .scale()
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        scale_to_dto(scale),
        &request_id,
        "请求成功",
    )))
}

/// `GET /me/holland`：最近一次测评；未测评返回 `data: null`。
pub async fn my_holland(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Option<HollandDto>>>, ApiError> {
    let latest = state
        .assessment
        .latest(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        latest.map(to_dto),
        &request_id,
        "请求成功",
    )))
}

/// `POST /me/holland/report`：为最近一次测评生成 AI 深度解读（写回该条记录）。
pub async fn my_holland_report(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<HollandDto>>, ApiError> {
    let record = state
        .assessment
        .generate_report(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "深度解读已生成",
    )))
}

/// `POST /me/holland`：提交一次测评（只追加，不覆盖历史）。
pub async fn submit_holland(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<SubmitHollandBody>,
) -> Result<Json<ApiResponse<HollandDto>>, ApiError> {
    let record = state
        .assessment
        .submit(&context.user, body.answers)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::created(
        to_dto(record),
        &request_id,
        "测评已保存",
    )))
}

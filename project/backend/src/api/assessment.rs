//! 职业测评 HTTP handler：`GET/POST /api/v1/me/holland`。
//!
//! 身份取自认证上下文；`code` 由服务层按六维分数重算，不由客户端指定。

use axum::Json;
use axum::extract::{Extension, State};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::auth_middleware::AuthContext;
use crate::domain::assessment::HollandResult;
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
    /// 原始作答（对象），原样留档。
    pub answers: Value,
    /// RIASEC 六维分数（0~100 的数字对象）。
    pub scores: Value,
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
        .submit(&context.user, body.answers, body.scores)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::created(
        to_dto(record),
        &request_id,
        "测评已保存",
    )))
}

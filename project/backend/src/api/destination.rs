//! 毕业去向 HTTP handler。
//!
//! 路由：
//! - `GET /me/destination`    学生自己的去向 + 汇总统计
//! - `PUT  /me/destination`   学生登记/更新去向（重置为待确认）
//! - `GET  /teacher/destinations`  教师端列表 + 分布汇总
//! - `POST /teacher/destinations/{student_id}/review` 教师确认/退回

use axum::Json;
use axum::extract::{Extension, Path, State};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::destination::{CareerOutcome, DestinationItem, DestinationSummary};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

#[derive(Serialize)]
pub struct CareerOutcomeDto {
    pub id: Uuid,
    pub kind: String,
    pub institution_id: Option<Uuid>,
    pub institution_name: Option<String>,
    pub company: Option<String>,
    pub position: Option<String>,
    pub status: String,
    pub reject_reason: Option<String>,
    pub confirmed_at: Option<String>,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct DestinationStatsDto {
    /// 升学/求职目标总数。
    pub targets: i64,
    /// 已登记录取结果锁定的目标数。
    pub locked: i64,
    /// 待老师确认的去向条数。
    pub pending: i64,
}

#[derive(Serialize)]
pub struct MyDestinationDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<CareerOutcomeDto>,
    pub stats: DestinationStatsDto,
}

#[derive(Serialize)]
pub struct TeacherDestinationDto {
    #[serde(flatten)]
    pub item: DestinationItem,
}

#[derive(Serialize)]
pub struct TeacherDestinationListDto {
    pub items: Vec<TeacherDestinationDto>,
    pub summary: DestinationSummary,
}

#[derive(Deserialize)]
pub struct DestinationUpsertRequest {
    pub kind: String,
    #[serde(default)]
    pub institution_id: Option<Uuid>,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub position: Option<String>,
}

#[derive(Deserialize)]
pub struct DestinationReviewRequest {
    /// `confirm` 确认 / `reject` 退回。
    pub action: String,
    #[serde(default)]
    pub reason: Option<String>,
}

fn outcome_dto(o: CareerOutcome) -> CareerOutcomeDto {
    CareerOutcomeDto {
        id: o.id,
        kind: o.kind,
        institution_id: o.institution_id,
        institution_name: o.institution_name,
        company: o.company,
        position: o.position,
        status: o.status,
        reject_reason: o.reject_reason,
        confirmed_at: o.confirmed_at.map(|t| t.to_rfc3339()),
        updated_at: o.updated_at.to_rfc3339(),
    }
}

pub async fn my_destination(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<MyDestinationDto>>, ApiError> {
    let student_id = context.user.user_id;
    let outcome = state
        .destination
        .my_outcome(student_id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let targets = state
        .plan
        .targets(student_id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let locked = targets.iter().filter(|t| t.locked).count() as i64;
    let pending = if outcome.as_ref().is_some_and(|o| o.status == "pending") {
        1
    } else {
        0
    };
    Ok(Json(ApiResponse::ok(
        MyDestinationDto {
            outcome: outcome.map(outcome_dto),
            stats: DestinationStatsDto {
                targets: targets.len() as i64,
                locked,
                pending,
            },
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn upsert_destination(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<DestinationUpsertRequest>,
) -> Result<Json<ApiResponse<CareerOutcomeDto>>, ApiError> {
    let outcome = state
        .destination
        .upsert(
            context.user.user_id,
            &payload.kind,
            payload.institution_id,
            payload.company.as_deref(),
            payload.position.as_deref(),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        outcome_dto(outcome),
        &request_id,
        "去向已登记，等待教师确认",
    )))
}

pub async fn teacher_list(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TeacherDestinationListDto>>, ApiError> {
    let (items, summary) = state
        .destination
        .teacher_list(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        TeacherDestinationListDto {
            items: items
                .into_iter()
                .map(|item| TeacherDestinationDto { item })
                .collect(),
            summary,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn teacher_review(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(student_id): Path<Uuid>,
    Json(payload): Json<DestinationReviewRequest>,
) -> Result<Json<ApiResponse<CareerOutcomeDto>>, ApiError> {
    let outcome = state
        .destination
        .review(
            &context.user,
            student_id,
            &payload.action,
            payload.reason.as_deref(),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        outcome_dto(outcome),
        &request_id,
        if payload.action.trim() == "confirm" {
            "已确认去向"
        } else {
            "已退回，学生可重新登记"
        },
    )))
}

//! 升学规划 HTTP handler。
//!
//! 路由：
//! - `GET|POST /plan/targets`        目标列表 / 新增目标
//! - `PATCH|DELETE /plan/targets/{id}` 更新 / 删除目标
//! - `GET /plan/current`             当前规划 + 最近打卡
//! - `POST /plan/generate`           AI 生成规划（经 ai-service）
//! - `GET|POST /plan/checkins`       打卡查询 / 打卡 upsert

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::application::plan::StudentBrief;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

#[derive(Serialize)]
pub struct StudyTargetDto {
    pub id: Uuid,
    pub kind: String,
    pub institution_id: Option<Uuid>,
    pub institution_name: Option<String>,
    pub major_id: Option<Uuid>,
    pub major_name: Option<String>,
    pub status: String,
    pub note: Option<String>,
    pub locked: bool,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct TargetListDto {
    pub items: Vec<StudyTargetDto>,
    /// 已登记录取结果（锁定）的目标数。
    pub locked_count: i64,
}

#[derive(Serialize)]
pub struct PlanCheckinDto {
    pub id: Uuid,
    pub log_date: String,
    pub task_key: String,
    pub minutes: i32,
    pub mock_score: Option<f64>,
    pub note: Option<String>,
}

#[derive(Serialize)]
pub struct PlanContentPhase {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weeks: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<String>,
}

#[derive(Serialize)]
pub struct CurrentPlanDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanDto>,
    pub checkins: Vec<PlanCheckinDto>,
    /// 最近 21 天是否打卡（用于日历格子）。
    pub checkin_days: Vec<String>,
}

#[derive(Serialize)]
pub struct PlanDto {
    pub id: Uuid,
    pub version: i32,
    /// 绑定的升学目标（前端据此在冲/稳/保卡片上回显「已生成」并联动选中态）。
    pub target_id: Option<Uuid>,
    pub title: String,
    /// 阶段化内容（`{phases:[{title,weeks,focus,tasks}], advice:[...]}`）。
    pub phases: Vec<PlanContentPhase>,
    pub advice: Vec<String>,
    pub generated_by: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct TargetCreateRequest {
    pub kind: String,
    #[serde(default)]
    pub institution_id: Option<Uuid>,
    #[serde(default)]
    pub major_id: Option<Uuid>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Deserialize)]
pub struct TargetUpdateRequest {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Deserialize)]
pub struct GenerateRequest {
    #[serde(default)]
    pub target_id: Option<Uuid>,
}

/// 学生水平基准（冲/稳/保分层的比较尺）。
#[derive(Serialize)]
pub struct BaselineDto {
    pub rank: Option<i32>,
    /// `manual`（手填）/ `estimated`（按分数插值）/ `none`
    pub rank_source: String,
    pub score: Option<i32>,
    /// `manual`（手填）/ `mock`（最近模考打卡）/ `none`
    pub score_source: String,
    pub score_date: Option<String>,
    pub sample_size: i64,
}

#[derive(Deserialize)]
pub struct BaselineUpdateRequest {
    #[serde(default)]
    pub score: Option<i32>,
    #[serde(default)]
    pub rank: Option<i32>,
}

#[derive(Deserialize)]
pub struct CheckinRequest {
    pub log_date: String,
    pub task_key: String,
    #[serde(default)]
    pub minutes: i32,
    #[serde(default)]
    pub mock_score: Option<f64>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Deserialize)]
pub struct CheckinQuery {
    #[serde(default)]
    pub days: Option<i32>,
}

fn target_dto(t: crate::domain::plan::StudyTarget) -> StudyTargetDto {
    StudyTargetDto {
        id: t.id,
        kind: t.kind,
        institution_id: t.institution_id,
        institution_name: t.institution_name,
        major_id: t.major_id,
        major_name: t.major_name,
        status: t.status,
        note: t.note,
        locked: t.locked,
        created_at: t.created_at.to_rfc3339(),
    }
}

fn plan_dto(p: crate::domain::plan::StudyPlan) -> PlanDto {
    // content 宽松解析：phases/advice 都允许缺省，避免 AI 输出抖动导致 500。
    let phases = p
        .content
        .get("phases")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let title = item.get("title").and_then(|v| v.as_str())?.to_string();
                    Some(PlanContentPhase {
                        title,
                        weeks: item
                            .get("weeks")
                            .and_then(|v| v.as_str())
                            .map(str::to_string),
                        focus: item
                            .get("focus")
                            .and_then(|v| v.as_str())
                            .map(str::to_string),
                        tasks: item
                            .get("tasks")
                            .and_then(|v| v.as_array())
                            .map(|tasks| {
                                tasks
                                    .iter()
                                    .filter_map(|t| t.as_str().map(str::to_string))
                                    .collect()
                            })
                            .unwrap_or_default(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let advice = p
        .content
        .get("advice")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    PlanDto {
        id: p.id,
        version: p.version,
        target_id: p.target_id,
        title: p.title,
        phases,
        advice,
        generated_by: p.generated_by,
        created_at: p.created_at.to_rfc3339(),
    }
}

fn checkin_dto(c: crate::domain::plan::PlanCheckin) -> PlanCheckinDto {
    PlanCheckinDto {
        id: c.id,
        log_date: c.log_date.to_string(),
        task_key: c.task_key,
        minutes: c.minutes,
        mock_score: c.mock_score,
        note: c.note,
    }
}

fn baseline_dto(b: crate::domain::plan::PlanBaseline) -> BaselineDto {
    BaselineDto {
        rank: b.rank,
        rank_source: b.rank_source,
        score: b.score,
        score_source: b.score_source,
        score_date: b.score_date.map(|d| d.to_string()),
        sample_size: b.sample_size,
    }
}

pub async fn get_baseline(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<BaselineDto>>, ApiError> {
    let baseline = state
        .plan
        .baseline(context.user.user_id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        baseline_dto(baseline),
        &request_id,
        "请求成功",
    )))
}

pub async fn update_baseline(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<BaselineUpdateRequest>,
) -> Result<Json<ApiResponse<BaselineDto>>, ApiError> {
    let baseline = state
        .plan
        .update_baseline(context.user.user_id, payload.score, payload.rank)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        baseline_dto(baseline),
        &request_id,
        "基准已更新",
    )))
}

pub async fn list_targets(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TargetListDto>>, ApiError> {
    let items = state
        .plan
        .targets(context.user.user_id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let locked_count = items.iter().filter(|t| t.locked).count() as i64;
    Ok(Json(ApiResponse::ok(
        TargetListDto {
            items: items.into_iter().map(target_dto).collect(),
            locked_count,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn create_target(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<TargetCreateRequest>,
) -> Result<Json<ApiResponse<StudyTargetDto>>, ApiError> {
    let target = state
        .plan
        .add_target(
            context.user.user_id,
            &payload.kind,
            payload.institution_id,
            payload.major_id,
            payload.note.as_deref(),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        target_dto(target),
        &request_id,
        "目标已添加",
    )))
}

pub async fn update_target(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(payload): Json<TargetUpdateRequest>,
) -> Result<Json<ApiResponse<StudyTargetDto>>, ApiError> {
    let target = state
        .plan
        .update_target(
            context.user.user_id,
            id,
            payload.status.as_deref(),
            payload.note.as_deref(),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        target_dto(target),
        &request_id,
        "目标已更新",
    )))
}

pub async fn delete_target(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .plan
        .delete_target(context.user.user_id, id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "目标已删除")))
}

pub async fn current_plan(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<CheckinQuery>,
) -> Result<Json<ApiResponse<CurrentPlanDto>>, ApiError> {
    let (plan, checkins) = state
        .plan
        .current(context.user.user_id, query.days.unwrap_or(30))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let checkin_days: Vec<String> = checkins.iter().map(|c| c.log_date.to_string()).collect();
    Ok(Json(ApiResponse::ok(
        CurrentPlanDto {
            plan: plan.map(plan_dto),
            checkins: checkins.into_iter().map(checkin_dto).collect(),
            checkin_days,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn generate_plan(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<GenerateRequest>,
) -> Result<Json<ApiResponse<PlanDto>>, ApiError> {
    let profile = context.profile.as_ref();
    let brief = StudentBrief {
        display_name: profile
            .and_then(|p| p.display_name.clone())
            .or_else(|| Some(context.user.username.clone())),
        college: profile.and_then(|p| p.college.clone()),
        major: profile.and_then(|p| p.major.clone()),
        grade: profile.and_then(|p| p.grade.clone()),
    };
    let plan = state
        .plan
        .generate(context.user.user_id, payload.target_id, &brief)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        plan_dto(plan),
        &request_id,
        "规划已生成",
    )))
}

pub async fn upsert_checkin(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<CheckinRequest>,
) -> Result<Json<ApiResponse<PlanCheckinDto>>, ApiError> {
    let log_date =
        NaiveDate::parse_from_str(payload.log_date.trim(), "%Y-%m-%d").map_err(|_| {
            AppError::validation("日期格式需为 YYYY-MM-DD").into_api(request_id.clone())
        })?;
    let checkin = state
        .plan
        .checkin(
            context.user.user_id,
            log_date,
            &payload.task_key,
            payload.minutes,
            payload.mock_score,
            payload.note.as_deref(),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        checkin_dto(checkin),
        &request_id,
        "打卡成功",
    )))
}

pub async fn list_checkins(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<CheckinQuery>,
) -> Result<Json<ApiResponse<Vec<PlanCheckinDto>>>, ApiError> {
    let items = state
        .plan
        .checkins(context.user.user_id, query.days.unwrap_or(30))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items.into_iter().map(checkin_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

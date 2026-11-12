//! 招聘流转 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET   /admin/applications`                 投递列表（job_id / status / keyword 过滤）
//! - `PATCH /admin/applications/{id}/status`     推进投递状态（写事件 + 通知学生）
//! - `GET   /admin/applications/summary`         投递状态分布汇总
//! - `GET   /admin/interviews`                   面试安排列表
//! - `GET   /admin/offers`                       Offer 列表

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::job_flow::{ApplicationRecord, NewApplication};
use crate::domain::notification::NotificationDraft;
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct ApplicationDto {
    pub id: Uuid,
    pub job_id: Uuid,
    pub job_title: String,
    pub company: String,
    pub student_id: Uuid,
    pub student_name: String,
    pub student_no: Option<String>,
    pub major: Option<String>,
    pub resume_title: Option<String>,
    pub status: String,
    pub cover_letter: Option<String>,
    pub last_remark: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ApplicationListDto {
    pub items: Vec<ApplicationDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct OfferDto {
    pub id: Uuid,
    pub application_id: Uuid,
    pub job_title: String,
    pub company: String,
    pub student_name: String,
    pub position: Option<String>,
    pub salary: Option<String>,
    pub status: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub responded_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct InterviewDto {
    pub id: Uuid,
    pub application_id: Uuid,
    pub job_title: String,
    pub company: String,
    pub student_name: String,
    pub round: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub mode: Option<String>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub status: String,
}

#[derive(Serialize)]
pub struct FlowSummaryDto {
    pub submitted: i64,
    pub screening: i64,
    pub interview: i64,
    pub offer: i64,
    pub accepted: i64,
    pub rejected: i64,
}

#[derive(Deserialize)]
pub struct ApplicationListQuery {
    pub job_id: Option<Uuid>,
    pub status: Option<String>,
    pub keyword: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
pub struct ApplicationStatusBody {
    pub status: String,
    #[serde(default)]
    pub remark: Option<String>,
}

#[derive(Deserialize)]
pub struct FlowLimitQuery {
    pub limit: Option<u32>,
}

#[derive(Deserialize)]
pub struct ApplyJobBody {
    pub job_id: Uuid,
    #[serde(default)]
    pub resume_id: Option<Uuid>,
    #[serde(default)]
    pub cover_letter: Option<String>,
}

fn app_to_dto(r: ApplicationRecord) -> ApplicationDto {
    ApplicationDto {
        id: r.id,
        job_id: r.job_id,
        job_title: r.job_title,
        company: r.company,
        student_id: r.student_id,
        student_name: r.student_name,
        student_no: r.student_no,
        major: r.major,
        resume_title: r.resume_title,
        status: r.status,
        cover_letter: r.cover_letter,
        last_remark: r.last_remark,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

// ---- handler ----

/// `POST /me/applications`：学生投递职位（写库 + 通知全体管理员有新投递）。
pub async fn apply_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<ApplyJobBody>,
) -> Result<Json<ApiResponse<Uuid>>, ApiError> {
    let cover = body
        .cover_letter
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let id = state
        .job_flow
        .apply(
            &context.user,
            NewApplication {
                job_id: body.job_id,
                resume_id: body.resume_id,
                cover_letter: cover,
            },
        )
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    // 通知全体教师/管理员有新投递（副产物，失败不影响投递结果）
    state
        .notification
        .notify_role(
            "admin",
            NotificationDraft {
                user_id: None,
                kind: "job".to_string(),
                title: "收到新的职位投递".to_string(),
                content: format!(
                    "{} 投递了新职位，请到「招聘信息 · 投递处理」跟进",
                    context.user.username
                ),
                link: Some("/admin/jobs".to_string()),
            },
            "application.submitted",
            json!({ "application_id": id, "job_id": body.job_id }),
        )
        .await;

    Ok(Json(ApiResponse::created(
        id,
        &request_id,
        "投递成功，进展可在投递进度中查看",
    )))
}

pub async fn list_applications(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<ApplicationListQuery>,
) -> Result<Json<ApiResponse<ApplicationListDto>>, ApiError> {
    let page = q.page.unwrap_or(1);
    let page_size = q.page_size.unwrap_or(10);
    let (items, total) = state
        .job_flow
        .list_applications(
            &context.user,
            q.job_id,
            q.status,
            q.keyword,
            page,
            page_size,
        )
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ApplicationListDto {
            items: items.into_iter().map(app_to_dto).collect(),
            total,
            page: page.max(1),
            page_size: page_size.clamp(1, 100),
        },
        &request_id,
        "请求成功",
    )))
}

/// 推进投递状态并通知学生（通知失败不影响结果）。
pub async fn update_application_status(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<ApplicationStatusBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let (student_id, job_title, _old) = state
        .job_flow
        .set_application_status(&context.user, id, body.status.trim(), body.remark.clone())
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    let status_label = match body.status.trim() {
        "screening" => "简历筛选中",
        "interview" => "已进入面试环节",
        "offer" => "恭喜，收到 Offer！",
        "accepted" => "投递已确认录用，请按约定完成签约",
        "rejected" => "很遗憾，本次投递未能通过",
        _ => "投递状态已更新",
    };
    state
        .notification
        .notify(
            NotificationDraft {
                user_id: Some(student_id),
                kind: "job".to_string(),
                title: format!("「{job_title}」投递进展"),
                content: status_label.to_string(),
                link: Some("/applications".to_string()),
            },
            "application.updated",
            json!({ "application_id": id, "status": body.status.trim() }),
        )
        .await;

    Ok(Json(ApiResponse::ok(
        (),
        &request_id,
        "投递状态已更新并通知学生",
    )))
}

pub async fn flow_summary(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<FlowSummaryDto>>, ApiError> {
    let summary = state
        .job_flow
        .flow_summary(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        FlowSummaryDto {
            submitted: summary.submitted,
            screening: summary.screening,
            interview: summary.interview,
            offer: summary.offer,
            accepted: summary.accepted,
            rejected: summary.rejected,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn list_interviews(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<FlowLimitQuery>,
) -> Result<Json<ApiResponse<Vec<InterviewDto>>>, ApiError> {
    let items = state
        .job_flow
        .list_interviews(&context.user, q.limit.unwrap_or(50))
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items
            .into_iter()
            .map(|iv| InterviewDto {
                id: iv.id,
                application_id: iv.application_id,
                job_title: iv.job_title,
                company: iv.company,
                student_name: iv.student_name,
                round: iv.round,
                scheduled_at: iv.scheduled_at,
                mode: iv.mode,
                location: iv.location,
                meeting_url: iv.meeting_url,
                status: iv.status,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

pub async fn list_offers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<FlowLimitQuery>,
) -> Result<Json<ApiResponse<Vec<OfferDto>>>, ApiError> {
    let items = state
        .job_flow
        .list_offers(&context.user, q.limit.unwrap_or(50))
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items
            .into_iter()
            .map(|o| OfferDto {
                id: o.id,
                application_id: o.application_id,
                job_title: o.job_title,
                company: o.company,
                student_name: o.student_name,
                position: o.position,
                salary: o.salary,
                status: o.status,
                expires_at: o.expires_at,
                responded_at: o.responded_at,
                created_at: o.created_at,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

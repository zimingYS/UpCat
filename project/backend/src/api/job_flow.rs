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
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct ApplicationDto {
    pub id: Uuid,
    pub job_id: Uuid,
    pub job_title: String,
    pub company: String,
    /// 公司头像地址（同公司共享）。
    pub company_logo: Option<String>,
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
    pub company_logo: Option<String>,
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
    pub company_logo: Option<String>,
    pub student_name: String,
    pub round: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub mode: Option<String>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub status: String,
    /// 学生提交的改期 / 无法参加原因（NULL = 无待处理申请）。
    pub reschedule_note: Option<String>,
    pub reschedule_requested_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct FlowSummaryDto {
    pub submitted: i64,
    pub screening: i64,
    pub interview: i64,
    pub offer: i64,
    pub accepted: i64,
    pub rejected: i64,
    /// 学生主动撤回（统计剔除，不再占用漏斗）
    pub withdrawn: i64,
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
        company_logo: r.company_logo,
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
    // 面试安排与 Offer 发放用领域事件名推送，其余状态沿用通用事件。
    // 前端统一重拉 /notifications，事件名用于监控与契约对齐。
    let event_type = match body.status.trim() {
        "interview" => "interview.scheduled",
        "offer" => "offer.issued",
        _ => "application.updated",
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
            event_type,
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
            withdrawn: summary.withdrawn,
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
                company_logo: iv.company_logo,
                student_name: iv.student_name,
                round: iv.round,
                scheduled_at: iv.scheduled_at,
                mode: iv.mode,
                location: iv.location,
                meeting_url: iv.meeting_url,
                status: iv.status,
                reschedule_note: iv.reschedule_note,
                reschedule_requested_at: iv.reschedule_requested_at,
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
                company_logo: o.company_logo,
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

// ---- 学生端（本人视角）handler ----

/// `GET /me/applications`：学生本人的投递列表（含最近推进备注）。
pub async fn my_applications(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<FlowLimitQuery>,
) -> Result<Json<ApiResponse<Vec<ApplicationDto>>>, ApiError> {
    let items = state
        .job_flow
        .my_applications(&context.user, q.limit.unwrap_or(50))
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items.into_iter().map(app_to_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

/// `GET /me/interviews`：学生本人的面试安排。
pub async fn my_interviews(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<FlowLimitQuery>,
) -> Result<Json<ApiResponse<Vec<InterviewDto>>>, ApiError> {
    let items = state
        .job_flow
        .my_interviews(&context.user, q.limit.unwrap_or(50))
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
                company_logo: iv.company_logo,
                student_name: iv.student_name,
                round: iv.round,
                scheduled_at: iv.scheduled_at,
                mode: iv.mode,
                location: iv.location,
                meeting_url: iv.meeting_url,
                status: iv.status,
                reschedule_note: iv.reschedule_note,
                reschedule_requested_at: iv.reschedule_requested_at,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

#[derive(Debug, Deserialize)]
pub struct OfferRespondBody {
    /// `accept` / `reject`
    pub action: String,
}

/// `POST /me/interviews/{id}/confirm`：学生确认参加面试（待确认 → 已确认）。
pub async fn confirm_my_interview(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .job_flow
        .confirm_interview(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let draft = NotificationDraft {
        user_id: None,
        kind: "job".to_string(),
        title: "学生已确认参加面试".to_string(),
        content: format!(
            "{} 已确认参加面试，请到「招聘信息 · 面试安排」查看",
            context.user.username
        ),
        link: Some("/admin/jobs".to_string()),
    };
    let payload = json!({ "interview_id": id, "status": "confirmed" });
    for role in ["teacher", "admin"] {
        state
            .notification
            .notify_role(role, draft.clone(), "interview.confirmed", payload.clone())
            .await;
    }
    Ok(Json(ApiResponse::ok((), &request_id, "已确认参加面试")))
}

#[derive(Debug, Deserialize)]
pub struct RescheduleBody {
    /// 改期 / 无法参加的原因（必填，≤200 字）
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct ResolveRescheduleBody {
    /// `reschedule` = 改到新时间；`keep` = 维持原时间、驳回申请
    pub action: String,
    /// 新的面试时间（`action = reschedule` 时必填，ISO 8601）
    #[serde(default)]
    pub scheduled_at: Option<DateTime<Utc>>,
    /// 给学生的说明（可选，≤200 字）
    #[serde(default)]
    pub note: Option<String>,
}

/// `PATCH /admin/interviews/{id}/reschedule`（教师 / 管理员）：处理学生的改期申请。
///
/// 教师只能处理本人发布职位的面试（服务层按角色收窄）；处理结果写库并通知学生。
pub async fn resolve_interview_reschedule(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<ResolveRescheduleBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let action = body.action.trim().to_string();
    let hit = state
        .job_flow
        .resolve_interview_reschedule(
            &context.user,
            id,
            &action,
            body.scheduled_at,
            body.note.as_deref(),
        )
        .await
        .map_err(|e| e.into_api(request_id.clone()))?
        .ok_or_else(|| {
            AppError::not_found("面试不存在或不属于你发布的职位").into_api(request_id.clone())
        })?;

    let (student_id, company, job_title, scheduled_at) = hit;
    let when = scheduled_at
        .map(|t| t.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "原定时间".to_string());
    let (title, content) = if action == "reschedule" {
        (
            format!("「{job_title}」面试时间已调整"),
            format!("{company} · {job_title} 的面试已调整至 {when}，请留意最新安排。"),
        )
    } else {
        (
            format!("「{job_title}」面试安排已确认"),
            format!(
                "{company} · {job_title} 的面试维持原定时间 {when}，如仍无法参加请联系就业指导老师。"
            ),
        )
    };
    state
        .notification
        .notify(
            NotificationDraft {
                user_id: Some(student_id),
                kind: "job".to_string(),
                title,
                content,
                link: Some("/interview".to_string()),
            },
            "interview.reschedule_resolved",
            json!({ "interview_id": id, "action": action, "scheduled_at": scheduled_at }),
        )
        .await;

    Ok(Json(ApiResponse::ok(
        (),
        &request_id,
        if action == "reschedule" {
            "已调整面试时间并通知学生"
        } else {
            "已确认维持原时间并通知学生"
        },
    )))
}

/// `POST /me/applications/{id}/withdraw`：学生撤回投递（仅已投递 / 初筛中）。
pub async fn withdraw_my_application(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .job_flow
        .withdraw_application(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        (),
        &request_id,
        "已撤回投递，该职位可重新投递",
    )))
}

/// `POST /me/interviews/{id}/reschedule`：学生申请面试改期 / 说明无法参加。
pub async fn reschedule_my_interview(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<RescheduleBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let hit = state
        .job_flow
        .request_interview_reschedule(&context.user, id, &body.note)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    // 通知就业老师与管理员（副产物，失败不影响申请结果）
    if let Some((company, job_title)) = hit {
        let draft = NotificationDraft {
            user_id: None,
            kind: "job".to_string(),
            title: format!("面试改期申请：{company} · {job_title}"),
            content: format!(
                "{} 申请面试改期，原因：{}",
                context.user.username,
                body.note.trim()
            ),
            link: Some("/admin/jobs".to_string()),
        };
        let payload = json!({ "interview_id": id, "reason": body.note.trim() });
        for role in ["teacher", "admin"] {
            state
                .notification
                .notify_role(role, draft.clone(), "interview.reschedule", payload.clone())
                .await;
        }
    }

    Ok(Json(ApiResponse::ok(
        (),
        &request_id,
        "改期申请已提交，老师会尽快联系你",
    )))
}

/// `GET /me/offers`：学生本人的 Offer 列表。
pub async fn my_offers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<FlowLimitQuery>,
) -> Result<Json<ApiResponse<Vec<OfferDto>>>, ApiError> {
    let items = state
        .job_flow
        .my_offers(&context.user, q.limit.unwrap_or(50))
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
                company_logo: o.company_logo,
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

/// `POST /me/offers/{id}/respond`：学生答复 Offer（accept / reject）。
pub async fn respond_my_offer(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<OfferRespondBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let accept = match body.action.as_str() {
        "accept" => true,
        "reject" => false,
        _ => {
            return Err(
                AppError::validation("action 取值需为 accept 或 reject").into_api(request_id)
            );
        }
    };
    state
        .job_flow
        .respond_offer(&context.user, id, accept)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    // 学生答复后同步触达教师/管理员：此前只改库不推送，老师要手动刷新才看得到。
    let draft = NotificationDraft {
        user_id: None,
        kind: "job".to_string(),
        title: if accept {
            "学生已接受 Offer".to_string()
        } else {
            "学生已婉拒 Offer".to_string()
        },
        content: format!(
            "{} {}了 Offer，请到「招聘信息 · Offer 列表」跟进",
            context.user.username,
            if accept { "接受" } else { "婉拒" }
        ),
        link: Some("/admin/jobs".to_string()),
    };
    let payload = json!({ "offer_id": id, "action": body.action });
    for role in ["teacher", "admin"] {
        state
            .notification
            .notify_role(role, draft.clone(), "offer.responded", payload.clone())
            .await;
    }

    Ok(Json(ApiResponse::ok(
        (),
        &request_id,
        if accept {
            "已接受 Offer"
        } else {
            "已婉拒 Offer"
        },
    )))
}

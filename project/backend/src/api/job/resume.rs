//! 简历审核 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET  /admin/resumes`                列表（关键词 / 状态 / 分页，待审优先）
//! - `GET  /admin/resumes/stats`          看板统计
//! - `GET  /admin/resumes/{id}`           详情（含结构化正文）
//! - `GET  /admin/resumes/{id}/reviews`   审核链（按轮次升序）
//! - `POST /admin/resumes/{id}/review`    审核：`approved` / `needs_revision`

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Extension, Multipart, Path, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::notification::NotificationDraft;
use crate::domain::resume::{ResumeFilter, ResumeRecord};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct ResumeDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub student_name: String,
    /// 学生头像相对路径，null = 未设置。
    pub student_avatar_url: Option<String>,
    pub student_no: Option<String>,
    pub major: Option<String>,
    pub grade: Option<String>,
    /// 学生档案补充（右侧「学生档案」栏）
    pub class_name: Option<String>,
    pub gpa: Option<f64>,
    pub goal_direction: Option<String>,
    pub skill_tags: Vec<String>,
    pub holland_code: Option<String>,
    pub title: String,
    pub status: String,
    pub is_primary: bool,
    pub source: String,
    pub template: String,
    pub version: i32,
    pub content: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// 最近一次审核轮次；未审核为 null
    pub review_round: Option<i32>,
    pub review_verdict: Option<String>,
    pub review_comment: Option<String>,
    pub reviewer_name: Option<String>,
    pub reviewed_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct ResumeListDto {
    pub items: Vec<ResumeDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct ResumeStatsDto {
    pub total: i64,
    pub pending: i64,
    pub approved: i64,
    pub needs_revision: i64,
    pub draft: i64,
}

#[derive(Serialize)]
pub struct ReviewEntryDto {
    pub round: i32,
    pub verdict: String,
    pub comment: String,
    pub reviewer_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct ResumeListQuery {
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
pub struct ReviewBody {
    /// `approved` / `needs_revision`
    pub verdict: String,
    #[serde(default)]
    pub comment: Option<String>,
}

fn to_dto(record: ResumeRecord) -> ResumeDto {
    ResumeDto {
        id: record.id,
        student_id: record.student_id,
        student_name: record.student_name,
        student_avatar_url: record.student_avatar_url,
        student_no: record.student_no,
        major: record.major,
        grade: record.grade,
        class_name: record.class_name,
        gpa: record.gpa,
        goal_direction: record.goal_direction,
        skill_tags: record.skill_tags,
        holland_code: record.holland_code,
        title: record.title,
        status: record.status,
        is_primary: record.is_primary,
        source: record.source,
        template: record.template,
        version: record.version,
        content: record.content,
        created_at: record.created_at,
        updated_at: record.updated_at,
        review_round: record.review_round,
        review_verdict: record.review_verdict,
        review_comment: record.review_comment,
        reviewer_name: record.reviewer_name,
        reviewed_at: record.reviewed_at,
    }
}

// ---- handler ----

pub async fn list_resumes(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ResumeListQuery>,
) -> Result<Json<ApiResponse<ResumeListDto>>, ApiError> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(10).clamp(1, 100);
    let filter = ResumeFilter {
        keyword: query.keyword.filter(|k| !k.trim().is_empty()),
        status: query.status.filter(|s| !s.trim().is_empty()),
        page,
        page_size,
    };
    let (items, total) = state
        .resume
        .list(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ResumeListDto {
            items: items.into_iter().map(to_dto).collect(),
            total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn resume_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ResumeStatsDto>>, ApiError> {
    let stats = state
        .resume
        .stats(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ResumeStatsDto {
            total: stats.total,
            pending: stats.pending,
            approved: stats.approved,
            needs_revision: stats.needs_revision,
            draft: stats.draft,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let record = state
        .resume
        .get(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "请求成功",
    )))
}

pub async fn list_reviews(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<ReviewEntryDto>>>, ApiError> {
    let entries = state
        .resume
        .reviews(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        entries
            .into_iter()
            .map(|e| ReviewEntryDto {
                round: e.round,
                verdict: e.verdict,
                comment: e.comment,
                reviewer_name: e.reviewer_name,
                created_at: e.created_at,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

pub async fn review_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<ReviewBody>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    state
        .resume
        .review(
            &context.user,
            id,
            &body.verdict,
            body.comment.as_deref().unwrap_or_default(),
        )
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let record = state
        .resume
        .get(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    notify_resume_reviewed(&state, &record).await;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "审核完成",
    )))
}

/// 审核结论通知学生本人（站内通知 + `resume.reviewed` 实时事件）。
///
/// 只关心最近一次结论：`approved` 提示可以投递，`needs_revision` 提示按意见修改。
/// 通知失败不影响审核结果。
async fn notify_resume_reviewed(state: &AppState, record: &ResumeRecord) {
    let approved = record.review_verdict.as_deref() == Some("approved");
    let comment = record.review_comment.as_deref().unwrap_or("").trim();
    let title = if approved {
        "简历审核通过"
    } else {
        "简历需要修改"
    };
    let content = if comment.is_empty() {
        format!("《{}》已处理，请到简历页查看。", record.title)
    } else {
        format!("《{}》：{}", record.title, comment)
    };
    let draft = NotificationDraft {
        user_id: Some(record.student_id),
        kind: "resume".to_string(),
        title: title.to_string(),
        content,
        link: Some("/resume".to_string()),
    };
    let payload = json!({
        "resume_id": record.id,
        "result": record.review_verdict,
        "round": record.review_round,
        "comment": record.review_comment,
    });
    state
        .notification
        .notify(draft, "resume.reviewed", payload)
        .await;
}
// ---- 学生端 handler ----

pub async fn list_my_resumes(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<ResumeDto>>>, ApiError> {
    let items = state
        .resume
        .list_mine(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items.into_iter().map(to_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

pub async fn get_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let record = state
        .resume
        .get_mine(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "请求成功",
    )))
}
/// `POST /api/v1/me/resumes/upload` 上传简历文件（multipart）。
///
/// 接收 PDF / Word 文件，创建 source='upload' 的简历记录。
/// 当前版本仅存储文件元数据并创建占位简历，AI 解析待后续迭代接入。
pub async fn upload_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let mut multipart = multipart.map_err(|_| {
        AppError::validation("必须为 multipart/form-data").into_api(request_id.clone())
    })?;

    let mut file_name = String::new();
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::validation("multipart 请求体不合法").into_api(request_id.clone()))?
    {
        if field.name() == Some("file") {
            file_name = field.file_name().unwrap_or("").to_string();
            let bytes = field.bytes().await.map_err(|_| {
                AppError::validation("读取上传文件失败").into_api(request_id.clone())
            })?;
            file_bytes = Some(bytes.to_vec());
        }
    }

    let bytes = file_bytes
        .ok_or_else(|| AppError::validation("缺少上传文件").into_api(request_id.clone()))?;
    if file_name.is_empty() {
        return Err(AppError::validation("缺少文件名").into_api(request_id));
    }

    let record = state
        .resume
        .upload_mine(&context.user, &file_name, &bytes)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "上传成功",
    )))
}
// ---- 学生端 CRUD handler ----

#[derive(Deserialize)]
pub struct CreateResumeBody {
    pub title: String,
}

#[derive(Deserialize)]
pub struct UpdateResumeBody {
    pub title: String,
    pub content: Value,
    #[serde(default)]
    pub is_primary: Option<bool>,
}

/// `POST /api/v1/me/resumes` 创建在线简历（draft）。
pub async fn create_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateResumeBody>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let record = state
        .resume
        .create_mine(&context.user, &body.title)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "创建成功",
    )))
}

/// `PATCH /api/v1/me/resumes/{id}` 更新简历标题和正文。
pub async fn update_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateResumeBody>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let record = state
        .resume
        .update_mine(&context.user, id, &body.title, body.content)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    if body.is_primary == Some(true) {
        state
            .resume
            .set_primary_mine(&context.user, id)
            .await
            .map_err(|e| e.into_api(request_id.clone()))?;
    }
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "保存成功",
    )))
}

/// `DELETE /api/v1/me/resumes/{id}` 删除自己的简历。
pub async fn delete_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .resume
        .delete_mine(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

/// `POST /api/v1/me/resumes/{id}/submit` 提交审核（draft → pending）。
pub async fn submit_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let record = state
        .resume
        .submit_mine(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "已提交审核",
    )))
}

/// `POST /api/v1/me/resumes/{id}/ai-review` 生成 / 刷新 AI 诊断建议与优化稿。
pub async fn ai_review_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ResumeDto>>, ApiError> {
    let record = state
        .resume
        .advise_mine(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "AI 建议已生成",
    )))
}

/// `POST /api/v1/me/resumes/{id}/primary` 设为默认简历。
pub async fn set_primary_my_resume(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .resume
        .set_primary_mine(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "已设为默认")))
}

/// `GET /api/v1/{me|teacher}/resumes/{id}/download` 下载上传简历原件。
///
/// 学生只能下本人简历；教师/管理员可下任意（审核场景）。
/// 未存档（历史数据或在线简历）返回 404，正文给出可读原因。
pub async fn download_resume_file(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<axum::response::Response, ApiError> {
    use axum::response::IntoResponse;

    let hit = state
        .resume
        .download_original(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let Some((file_name, mime, bytes)) = hit else {
        return Err(
            AppError::not_found("该简历没有可下载的原件（在线简历或历史数据未存档）")
                .into_api(request_id),
        );
    };
    // RFC 5987 兼容：ASCII 文件名直接用，否则给 filename*=UTF-8'' 形式
    let disposition = if file_name.is_ascii() {
        format!("attachment; filename=\"{file_name}\"")
    } else {
        let encoded: String = file_name
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-') {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        format!("attachment; filename*=UTF-8''{encoded}")
    };
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, mime),
            (axum::http::header::CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response())
}

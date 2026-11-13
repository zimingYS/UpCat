//! 用户管理 HTTP handler：仅 system_admin 可操作。

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::user_manage::{
    CreateUserCmd, StudentFilter, StudentRecord, UpdateUserCmd, UserListFilter,
};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::infrastructure::cache::KEY_ADMIN_OVERVIEW;
use crate::state::AppState;

/// 账号变更后失效大盘缓存（用户规模卡片依赖 users 表）。
async fn invalidate_stats(state: &AppState) {
    state.cache.del(&[KEY_ADMIN_OVERVIEW]).await;
}

use axum::extract::Extension;

// ---- DTO ----

#[derive(Serialize)]
pub struct UserDto {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub student_no: Option<String>,
    pub roles: Vec<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub status: String,
    /// 头像相对路径，null = 未设置。
    pub avatar_url: Option<String>,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct UserListDto {
    pub items: Vec<UserDto>,
    pub total: i64,
}

#[derive(Deserialize)]
pub struct ListUserQuery {
    pub search: Option<String>,
    pub role: Option<String>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Deserialize)]
pub struct CreateUserBody {
    pub username: String,
    pub display_name: Option<String>,
    pub password: String,
    pub roles: Vec<String>,
    pub student_no: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateUserBody {
    pub display_name: Option<String>,
    pub password: Option<String>,
    pub roles: Option<Vec<String>>,
    pub student_no: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

// ---- 学生名单 DTO ----

#[derive(Serialize)]
pub struct StudentDto {
    pub user_id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub student_no: Option<String>,
    pub grade: Option<String>,
    pub major: Option<String>,
    pub college: Option<String>,
    pub class_name: Option<String>,
    pub gpa: Option<f64>,
    pub status: String,
    /// 头像相对路径，null = 未设置。
    pub avatar_url: Option<String>,
    /// 指导老师账号 id / 显示名；null = 未分配。
    pub advisor_id: Option<Uuid>,
    pub advisor_name: Option<String>,
    /// 去向登记状态：`pending` / `confirmed`；null = 未登记。
    pub dest_status: Option<String>,
    /// 去向摘要（如「字节跳动」/「武汉大学」）；未登记 null。
    pub dest_summary: Option<String>,
    /// 去向类别：`employment` / `further_study` / `job_hunting`。
    pub dest_kind: Option<String>,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct StudentSummaryDto {
    pub total: i64,
    pub active: i64,
    pub with_gpa: i64,
    pub avg_gpa: f64,
    /// 去向待确认人数。
    pub dest_pending: i64,
    /// 去向已确认人数。
    pub dest_confirmed: i64,
    /// 未登记去向人数。
    pub dest_unregistered: i64,
    /// 当前口径下的班级数。
    pub classes: i64,
}

#[derive(Serialize)]
pub struct StudentListDto {
    pub items: Vec<StudentDto>,
    pub total: i64,
    /// 年级筛选项（已填档案的年级去重，倒序）
    pub grades: Vec<String>,
    /// 班级筛选项（已填档案的班级去重）
    pub classes: Vec<String>,
    pub summary: StudentSummaryDto,
}

#[derive(Deserialize)]
pub struct ListStudentQuery {
    pub search: Option<String>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    /// 去向登记状态：pending / confirmed / none（未登记）
    pub dest_status: Option<String>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

fn to_dto(r: crate::domain::user_manage::UserRecord) -> UserDto {
    UserDto {
        id: r.id,
        username: r.username,
        display_name: r.display_name,
        student_no: r.student_no,
        roles: r.roles,
        email: r.email,
        phone: r.phone,
        status: r.status,
        avatar_url: r.avatar_url,
        created_at: r.created_at.to_rfc3339(),
    }
}

fn student_to_dto(r: StudentRecord) -> StudentDto {
    StudentDto {
        user_id: r.user_id,
        username: r.username,
        display_name: r.display_name,
        student_no: r.student_no,
        grade: r.grade,
        major: r.major,
        college: r.college,
        class_name: r.class_name,
        gpa: r.gpa,
        status: r.status,
        avatar_url: r.avatar_url,
        advisor_id: r.advisor_id,
        advisor_name: r.advisor_name,
        dest_status: r.dest_status,
        dest_summary: r.dest_summary,
        dest_kind: r.dest_kind,
        created_at: r.created_at.to_rfc3339(),
    }
}

// ---- handler ----

pub async fn list_users(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<ListUserQuery>,
) -> Result<Json<ApiResponse<UserListDto>>, ApiError> {
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(10).clamp(1, 100);
    let filter = UserListFilter {
        search: q
            .search
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string()),
        role: q.role.filter(|s| !s.trim().is_empty()),
        status: q.status.filter(|s| !s.trim().is_empty()),
        limit: page_size,
        offset: (page - 1) * page_size,
    };
    let total = state
        .user_manage
        .count(&context.user, &filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let users = state
        .user_manage
        .list(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        UserListDto {
            items: users.into_iter().map(to_dto).collect(),
            total,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn create_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateUserBody>,
) -> Result<(StatusCode, Json<ApiResponse<UserDto>>), ApiError> {
    if body.username.trim().is_empty() || body.password.is_empty() {
        return Err(crate::error::AppError::validation("用户名和密码不能为空").into_api(request_id));
    }
    if !body.username.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(
            crate::error::AppError::validation("用户名只允许数字和字母").into_api(request_id)
        );
    }
    let cmd = CreateUserCmd {
        username: body.username.trim().to_string(),
        display_name: body.display_name,
        password_hash: body.password,
        roles: body.roles,
        student_no: body.student_no,
        email: body.email,
        phone: body.phone,
    };
    let user = state
        .user_manage
        .create(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    invalidate_stats(&state).await;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(to_dto(user), &request_id, "创建成功")),
    ))
}

pub async fn update_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateUserBody>,
) -> Result<Json<ApiResponse<UserDto>>, ApiError> {
    let cmd = UpdateUserCmd {
        display_name: body.display_name,
        password_hash: body.password,
        roles: body.roles,
        student_no: body.student_no,
        email: body.email,
        phone: body.phone,
    };
    let user = state
        .user_manage
        .update(&context.user, id, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    invalidate_stats(&state).await;
    Ok(Json(ApiResponse::ok(to_dto(user), &request_id, "更新成功")))
}

pub async fn toggle_user_status(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<UserDto>>, ApiError> {
    let user = state
        .user_manage
        .toggle_status(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    invalidate_stats(&state).await;
    Ok(Json(ApiResponse::ok(to_dto(user), &request_id, "操作成功")))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .user_manage
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    invalidate_stats(&state).await;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

/// `GET /api/v1/admin/students` —— 学生名单（账号 + 学生档案只读视图）。
///
/// 单次请求同时返回：分页列表、筛选后总数、年级筛选项、全站学生汇总，
/// 前端不必为了顶部卡片再发 3 个计数请求。
pub async fn list_students(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<ListStudentQuery>,
) -> Result<Json<ApiResponse<StudentListDto>>, ApiError> {
    let status = q.status.filter(|s| !s.trim().is_empty());
    if let Some(ref status) = status
        && !matches!(status.as_str(), "active" | "disabled")
    {
        return Err(AppError::validation("状态只允许 active / disabled").into_api(request_id));
    }
    let dest_status = q.dest_status.filter(|s| !s.trim().is_empty());
    if let Some(ref dest) = dest_status
        && !matches!(dest.as_str(), "pending" | "confirmed" | "none")
    {
        return Err(
            AppError::validation("去向状态只允许 pending / confirmed / none").into_api(request_id),
        );
    }
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(10).clamp(1, 100);
    let filter = StudentFilter {
        search: q
            .search
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string()),
        grade: q.grade.filter(|s| !s.trim().is_empty()),
        status,
        class_name: q.class_name.filter(|s| !s.trim().is_empty()),
        dest_status,
        advisor_id: None,
        limit: page_size,
        offset: (page - 1) * page_size,
    };

    let total = state
        .user_manage
        .count_students(&context.user, &filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let students = state
        .user_manage
        .list_students(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let (grades, summary) = state
        .user_manage
        .student_overview(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let classes = state
        .user_manage
        .student_classes(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        StudentListDto {
            items: students.into_iter().map(student_to_dto).collect(),
            total,
            grades,
            classes,
            summary: StudentSummaryDto {
                total: summary.total,
                active: summary.active,
                with_gpa: summary.with_gpa,
                avg_gpa: summary.avg_gpa,
                dest_pending: summary.dest_pending,
                dest_confirmed: summary.dest_confirmed,
                dest_unregistered: summary.dest_unregistered,
                classes: summary.classes,
            },
        },
        &request_id,
        "请求成功",
    )))
}

// ---- 学生详情聚合 DTO ----

#[derive(Serialize)]
pub struct StudyTargetDto {
    pub kind: String,
    pub status: String,
    pub note: Option<String>,
    pub institution_name: Option<String>,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct DestinationInfoDto {
    pub kind: String,
    pub status: String,
    pub company: Option<String>,
    pub institution_name: Option<String>,
    pub position: Option<String>,
    pub reject_reason: Option<String>,
    pub confirmed_at: Option<String>,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct StudentDetailDto {
    pub user_id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// 头像相对路径，null = 未设置。
    pub avatar_url: Option<String>,
    /// 指导老师账号 id / 显示名；null = 未分配。
    pub advisor_id: Option<Uuid>,
    pub advisor_name: Option<String>,
    pub student_no: Option<String>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub major: Option<String>,
    pub college: Option<String>,
    pub gpa: Option<f64>,
    pub goal_direction: Option<String>,
    pub skill_tags: Vec<String>,
    pub bio: Option<String>,
    /// 最近一次霍兰德测评代码（如 `IRC`）；未测评 null。
    pub holland_code: Option<String>,
    pub targets: Vec<StudyTargetDto>,
    pub destination: Option<DestinationInfoDto>,
}

/// `GET /api/v1/admin/students/{user_id}` —— 学生详情聚合（学籍 + 测评 + 升学目标 + 去向）。
pub async fn student_detail(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(user_id): Path<Uuid>,
) -> Result<Json<ApiResponse<StudentDetailDto>>, ApiError> {
    let detail = state
        .user_manage
        .student_detail(&context.user, user_id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        StudentDetailDto {
            user_id: detail.user_id,
            username: detail.username,
            display_name: detail.display_name,
            email: detail.email,
            phone: detail.phone,
            avatar_url: detail.avatar_url,
            advisor_id: detail.advisor_id,
            advisor_name: detail.advisor_name,
            student_no: detail.student_no,
            grade: detail.grade,
            class_name: detail.class_name,
            major: detail.major,
            college: detail.college,
            gpa: detail.gpa,
            goal_direction: detail.goal_direction,
            skill_tags: detail.skill_tags,
            bio: detail.bio,
            holland_code: detail.holland_code,
            targets: detail
                .targets
                .into_iter()
                .map(|t| StudyTargetDto {
                    kind: t.kind,
                    status: t.status,
                    note: t.note,
                    institution_name: t.institution_name,
                    created_at: t.created_at.to_rfc3339(),
                })
                .collect(),
            destination: detail.destination.map(|d| DestinationInfoDto {
                kind: d.kind,
                status: d.status,
                company: d.company,
                institution_name: d.institution_name,
                position: d.position,
                reject_reason: d.reject_reason,
                confirmed_at: d.confirmed_at.map(|t| t.to_rfc3339()),
                updated_at: d.updated_at.to_rfc3339(),
            }),
        },
        &request_id,
        "请求成功",
    )))
}

#[derive(Deserialize)]
pub struct NotifyStudentBody {
    pub title: String,
    pub content: String,
}

/// `POST /api/v1/admin/students/{user_id}/notify` —— 管理员给学生发站内信。
/// `POST /api/v1/teacher/students/{user_id}/notify` —— 教师给**本人名下**学生发站内信（越权 403）。
pub async fn notify_student(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(user_id): Path<Uuid>,
    Json(body): Json<NotifyStudentBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    if !context.user.is_admin() {
        if !context.user.is_teacher() {
            return Err(AppError::forbidden("仅管理员或教师可发送站内信").into_api(request_id));
        }
        // 复用「我的学生」鉴权：不在名下直接 403，避免教师向任意学生群发。
        state
            .user_manage
            .teacher_student_detail(&context.user, user_id)
            .await
            .map_err(|e| e.into_api(request_id.clone()))?;
    }
    let title = body.title.trim();
    let content = body.content.trim();
    if title.is_empty() || content.is_empty() {
        return Err(AppError::validation("标题和内容不能为空").into_api(request_id));
    }
    if title.chars().count() > 60 || content.chars().count() > 500 {
        return Err(
            AppError::validation("标题不超过 60 字，内容不超过 500 字").into_api(request_id)
        );
    }
    state
        .notification
        .notify(
            crate::domain::notification::NotificationDraft {
                user_id: Some(user_id),
                kind: "system".to_string(),
                title: title.to_string(),
                content: content.to_string(),
                link: None,
            },
            "admin.message",
            serde_json::json!({ "user_id": user_id }),
        )
        .await;
    Ok(Json(ApiResponse::ok((), &request_id, "站内信已发送")))
}

// ---- 师生绑定 ----

/// 指导老师选项（管理端分配下拉）。
#[derive(Serialize)]
pub struct TeacherDto {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    /// 当前名下学生数。
    pub student_count: i64,
}

/// `GET /api/v1/admin/teachers` —— 教师账号列表（含名下学生数），供分配指导老师。
pub async fn list_teachers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<TeacherDto>>>, ApiError> {
    let teachers = state
        .user_manage
        .list_teachers(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        teachers
            .into_iter()
            .map(|t| TeacherDto {
                id: t.id,
                username: t.username,
                display_name: t.display_name,
                avatar_url: t.avatar_url,
                student_count: t.student_count,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

#[derive(Deserialize)]
pub struct AssignAdvisorBody {
    /// 目标指导老师；null = 解除绑定。
    pub advisor_id: Option<Uuid>,
}

/// `PUT /api/v1/admin/students/{user_id}/advisor` —— 分配 / 改派 / 解除指导老师。
pub async fn assign_advisor(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(user_id): Path<Uuid>,
    Json(body): Json<AssignAdvisorBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .user_manage
        .assign_advisor(&context.user, user_id, body.advisor_id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let message = if body.advisor_id.is_some() {
        "已分配指导老师"
    } else {
        "已解除指导老师"
    };
    Ok(Json(ApiResponse::ok((), &request_id, message)))
}

#[derive(Deserialize)]
pub struct AssignClassAdvisorBody {
    pub grade: String,
    pub class_name: String,
    /// 目标指导老师；null = 解除该班全部学生的绑定。
    pub advisor_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct AssignClassAdvisorDto {
    /// 受影响的学生数
    pub updated: u64,
}

/// `PUT /api/v1/admin/classes/advisor` —— 按「年级 + 班级」批量分配指导老师（班主任制）。
pub async fn assign_class_advisor(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<AssignClassAdvisorBody>,
) -> Result<Json<ApiResponse<AssignClassAdvisorDto>>, ApiError> {
    let updated = state
        .user_manage
        .assign_class_advisor(
            &context.user,
            &body.grade,
            &body.class_name,
            body.advisor_id,
        )
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let message = if updated == 0 {
        "该班级下暂无学生"
    } else if body.advisor_id.is_some() {
        "已按班级分配指导老师"
    } else {
        "已解除该班指导老师"
    };
    Ok(Json(ApiResponse::ok(
        AssignClassAdvisorDto { updated },
        &request_id,
        message,
    )))
}

/// 把查询参数转成学生过滤条件（管理端 / 教师端共用）。
fn student_filter_from_query(
    q: &ListStudentQuery,
    request_id: &RequestId,
) -> Result<StudentFilter, ApiError> {
    let status = q.status.clone().filter(|s| !s.trim().is_empty());
    if let Some(ref status) = status
        && !matches!(status.as_str(), "active" | "disabled")
    {
        return Err(
            AppError::validation("状态只允许 active / disabled").into_api(request_id.clone())
        );
    }
    let dest_status = q.dest_status.clone().filter(|s| !s.trim().is_empty());
    if let Some(ref dest) = dest_status
        && !matches!(dest.as_str(), "pending" | "confirmed" | "none")
    {
        return Err(
            AppError::validation("去向状态只允许 pending / confirmed / none")
                .into_api(request_id.clone()),
        );
    }
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(10).clamp(1, 100);
    Ok(StudentFilter {
        search: q
            .search
            .clone()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string()),
        grade: q.grade.clone().filter(|s| !s.trim().is_empty()),
        status,
        class_name: q.class_name.clone().filter(|s| !s.trim().is_empty()),
        dest_status,
        advisor_id: None,
        limit: page_size,
        offset: (page - 1) * page_size,
    })
}

/// `GET /api/v1/teacher/students` —— 教师名下学生名单（字段与管理端一致）。
pub async fn teacher_students(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(q): Query<ListStudentQuery>,
) -> Result<Json<ApiResponse<StudentListDto>>, ApiError> {
    let filter = student_filter_from_query(&q, &request_id)?;
    let total = state
        .user_manage
        .teacher_count_students(&context.user, &filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let students = state
        .user_manage
        .teacher_students(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let (grades, classes, summary) = state
        .user_manage
        .teacher_overview(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        StudentListDto {
            items: students.into_iter().map(student_to_dto).collect(),
            total,
            grades,
            classes,
            summary: StudentSummaryDto {
                total: summary.total,
                active: summary.active,
                with_gpa: summary.with_gpa,
                avg_gpa: summary.avg_gpa,
                dest_pending: summary.dest_pending,
                dest_confirmed: summary.dest_confirmed,
                dest_unregistered: summary.dest_unregistered,
                classes: summary.classes,
            },
        },
        &request_id,
        "请求成功",
    )))
}

/// `GET /api/v1/teacher/students/{user_id}` —— 教师查看名下学生详情。
pub async fn teacher_student_detail(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(user_id): Path<Uuid>,
) -> Result<Json<ApiResponse<StudentDetailDto>>, ApiError> {
    let detail = state
        .user_manage
        .teacher_student_detail(&context.user, user_id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        StudentDetailDto {
            user_id: detail.user_id,
            username: detail.username,
            display_name: detail.display_name,
            email: detail.email,
            phone: detail.phone,
            avatar_url: detail.avatar_url,
            advisor_id: detail.advisor_id,
            advisor_name: detail.advisor_name,
            student_no: detail.student_no,
            grade: detail.grade,
            class_name: detail.class_name,
            major: detail.major,
            college: detail.college,
            gpa: detail.gpa,
            goal_direction: detail.goal_direction,
            skill_tags: detail.skill_tags,
            bio: detail.bio,
            holland_code: detail.holland_code,
            targets: detail
                .targets
                .into_iter()
                .map(|t| StudyTargetDto {
                    kind: t.kind,
                    status: t.status,
                    note: t.note,
                    institution_name: t.institution_name,
                    created_at: t.created_at.to_rfc3339(),
                })
                .collect(),
            destination: detail.destination.map(|d| DestinationInfoDto {
                kind: d.kind,
                status: d.status,
                company: d.company,
                institution_name: d.institution_name,
                position: d.position,
                reject_reason: d.reject_reason,
                confirmed_at: d.confirmed_at.map(|t| t.to_rfc3339()),
                updated_at: d.updated_at.to_rfc3339(),
            }),
        },
        &request_id,
        "请求成功",
    )))
}

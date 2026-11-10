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
    pub school_id: Option<Uuid>,
    pub school_name: Option<String>,
    pub status: String,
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
    pub school_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct UpdateUserBody {
    pub display_name: Option<String>,
    pub password: Option<String>,
    pub roles: Option<Vec<String>>,
    pub student_no: Option<String>,
    pub school_id: Option<Uuid>,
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
    pub school_name: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct StudentSummaryDto {
    pub total: i64,
    pub active: i64,
    pub with_gpa: i64,
    pub avg_gpa: f64,
}

#[derive(Serialize)]
pub struct StudentListDto {
    pub items: Vec<StudentDto>,
    pub total: i64,
    /// 年级筛选项（已填档案的年级去重，倒序）
    pub grades: Vec<String>,
    pub summary: StudentSummaryDto,
}

#[derive(Deserialize)]
pub struct ListStudentQuery {
    pub search: Option<String>,
    pub grade: Option<String>,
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
        school_id: r.school_id,
        school_name: r.school_name,
        status: r.status,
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
        school_name: r.school_name,
        status: r.status,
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
        school_id: body.school_id,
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
    let cmd = UpdateUserBody {
        display_name: body.display_name,
        password: body.password,
        roles: body.roles,
        student_no: body.student_no,
        school_id: body.school_id,
    };
    let cmd = UpdateUserCmd {
        display_name: cmd.display_name,
        password_hash: cmd.password,
        roles: cmd.roles,
        student_no: cmd.student_no,
        school_id: cmd.school_id,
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
    if let Some(ref status) = status {
        if !matches!(status.as_str(), "active" | "disabled") {
            return Err(AppError::validation("状态只允许 active / disabled").into_api(request_id));
        }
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

    Ok(Json(ApiResponse::ok(
        StudentListDto {
            items: students.into_iter().map(student_to_dto).collect(),
            total,
            grades,
            summary: StudentSummaryDto {
                total: summary.total,
                active: summary.active,
                with_gpa: summary.with_gpa,
                avg_gpa: summary.avg_gpa,
            },
        },
        &request_id,
        "请求成功",
    )))
}

//! 用户管理 HTTP handler：仅 system_admin 可操作。

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::user_manage::{CreateUserCmd, UpdateUserCmd, UserListFilter};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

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
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

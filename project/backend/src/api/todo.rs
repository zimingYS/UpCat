//! 待办 API：列表 / 统计 / 创建 / 完成 / 删除（5 个薄 Handler）。
//!
//! 薄 Handler 约定：只做参数解析/校验、调用用例与 DTO 转换；身份一律取自 `AuthContext`，
//! **不读取**请求体中的 `user_id`。`deadline` 以 ISO 日期字符串（`YYYY-MM-DD`）收发。

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::api::repair::ApiJson;
use crate::domain::todo::TodoItem;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

/// 创建待办请求体（`deadline` 为 ISO 日期字符串，由 Handler 解析为 `NaiveDate`）。
#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
    pub deadline: String,
}

/// 待办响应 DTO（`deadline` 格式化为 `YYYY-MM-DD`）。
#[derive(Debug, Serialize)]
pub struct TodoDto {
    pub id: Uuid,
    pub title: String,
    pub source: String,
    pub deadline: String,
    pub status: String,
}

/// 待办统计响应 DTO。
#[derive(Debug, Serialize)]
pub struct TodoStatsDto {
    pub today: i64,
    pub week: i64,
    pub done: i64,
}

fn to_todo_dto(item: TodoItem) -> TodoDto {
    TodoDto {
        id: item.id,
        title: item.title,
        source: item.source,
        deadline: item.deadline.format("%Y-%m-%d").to_string(),
        status: item.status,
    }
}

/// `GET /todos`
pub async fn list_todos(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<TodoDto>>>, ApiError> {
    match state.todo.list(&context.user).await {
        Ok(items) => Ok(Json(ApiResponse::ok(
            items.into_iter().map(to_todo_dto).collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /todos/stats`
pub async fn todo_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TodoStatsDto>>, ApiError> {
    match state.todo.stats(&context.user).await {
        Ok(stats) => Ok(Json(ApiResponse::ok(
            TodoStatsDto {
                today: stats.today,
                week: stats.week,
                done: stats.done,
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /todos`（201）
pub async fn create_todo(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    ApiJson(payload): ApiJson<CreateTodoRequest>,
) -> Result<(StatusCode, Json<ApiResponse<TodoDto>>), ApiError> {
    let deadline = NaiveDate::parse_from_str(&payload.deadline, "%Y-%m-%d").map_err(|_| {
        AppError::Validation {
            message: "日期格式非法".to_string(),
            details: Some(serde_json::json!({ "field": "deadline" })),
        }
        .into_api(request_id.clone())
    })?;
    match state.todo.create(payload.title, deadline, &context.user).await {
        Ok(item) => Ok((
            StatusCode::CREATED,
            Json(ApiResponse::created(
                to_todo_dto(item),
                &request_id,
                "创建成功",
            )),
        )),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `PUT /todos/{id}/complete`
pub async fn complete_todo(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    match state.todo.complete(id, &context.user).await {
        Ok(()) => Ok(Json(ApiResponse::ok((), &request_id, "操作成功"))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `DELETE /todos/{id}`
pub async fn delete_todo(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    match state.todo.delete(id, &context.user).await {
        Ok(()) => Ok(Json(ApiResponse::ok((), &request_id, "操作成功"))),
        Err(err) => Err(err.into_api(request_id)),
    }
}
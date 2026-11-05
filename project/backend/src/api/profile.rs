//! 个人历史 HTTP handler：`GET /profile/chats`、`GET /profile/feedbacks`。
//!
//! 薄 Handler：只做参数解析、调用用例与 DTO 转换；身份一律取自 `AuthContext`，
//! **不读取**查询参数中的身份字段。`last_time`/`time` 以 ISO 8601 字符串序列化
//! （chrono `DateTime<Utc>` 的默认 serde 行为）。

use axum::Json;
use axum::extract::{Extension, State};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::profile::{ChatSession, FeedbackItem};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ChatSessionDto {
    pub id: Uuid,
    pub title: String,
    pub message_count: i32,
    pub last_time: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct FeedbackItemDto {
    pub id: Uuid,
    pub question: String,
    pub rating: String,
    pub remark: String,
    pub time: DateTime<Utc>,
}

/// `GET /api/v1/profile/chats`
pub async fn list_chats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<ChatSessionDto>>>, ApiError> {
    match state.profile.list_chats(&context.user).await {
        Ok(items) => Ok(Json(ApiResponse::ok(
            items.into_iter().map(to_chat_dto).collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/profile/feedbacks`
pub async fn list_feedbacks(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<FeedbackItemDto>>>, ApiError> {
    match state.profile.list_feedbacks(&context.user).await {
        Ok(items) => Ok(Json(ApiResponse::ok(
            items.into_iter().map(to_feedback_dto).collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_chat_dto(s: ChatSession) -> ChatSessionDto {
    ChatSessionDto {
        id: s.id,
        title: s.title,
        message_count: s.message_count,
        last_time: s.last_time,
    }
}

fn to_feedback_dto(f: FeedbackItem) -> FeedbackItemDto {
    FeedbackItemDto {
        id: f.id,
        question: f.question,
        rating: f.rating,
        remark: f.remark,
        time: f.time,
    }
}
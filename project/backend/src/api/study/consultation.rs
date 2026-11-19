//! 师生咨询 HTTP 接口。
//!
//! 路由（全部需登录，角色在 application 层校验）：
//! - `GET  /chat/teachers`            可咨询教师列表（学生发起会话时选择）
//! - `GET  /chat/sessions`            我的会话列表（学生/教师各自视角）
//! - `POST /chat/sessions`            学生发起咨询（同教师已有 open 会话则复用）
//! - `GET  /chat/sessions/{id}`       会话详情（消息 + 已读推进）
//! - `POST /chat/sessions/{id}/close` 结束会话
//! - `POST /chat/messages`            发送消息（REST 落库，WS 负责即时推送）
//!
//! 说明：返回体直接复用领域结构（`ConsultationSummary` 等），字段改名即等于破坏线上契约。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::consultation::{
    ConsultationDetail, ConsultationMessage, ConsultationSummary, TeacherOption,
};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

/// `GET /chat/teachers`
pub async fn list_teachers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<TeacherOption>>>, ApiError> {
    let items = state
        .consultation
        .teachers(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(items, &request_id, "ok")))
}

/// `GET /chat/sessions`
pub async fn list_sessions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<ConsultationSummary>>>, ApiError> {
    let items = state
        .consultation
        .list(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(items, &request_id, "ok")))
}

/// `GET /chat/sessions/{id}?limit=100`
#[derive(Deserialize)]
pub struct DetailQuery {
    /// 返回最近 N 条消息（默认 100，上限 200）
    pub limit: Option<i64>,
}

pub async fn get_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Query(query): Query<DetailQuery>,
) -> Result<Json<ApiResponse<ConsultationDetail>>, ApiError> {
    let detail = state
        .consultation
        .detail(&context.user, id, query.limit)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(detail, &request_id, "ok")))
}

/// `POST /chat/sessions`
#[derive(Deserialize)]
pub struct CreateSessionBody {
    pub teacher_id: Uuid,
    /// 咨询主题；省略时用「就业咨询」
    #[serde(default)]
    pub subject: Option<String>,
}

#[derive(serde::Serialize)]
pub struct CreateSessionDto {
    pub id: Uuid,
    /// `false` 表示复用了已有的进行中会话
    pub created: bool,
}

pub async fn create_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateSessionBody>,
) -> Result<(StatusCode, Json<ApiResponse<CreateSessionDto>>), ApiError> {
    let (id, created) = state
        .consultation
        .create(&context.user, body.teacher_id, body.subject)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let dto = CreateSessionDto { id, created };
    // 复用已有会话不是「创建」，返回 200；包络里的 code 与 HTTP 状态保持一致
    if created {
        Ok((
            StatusCode::CREATED,
            Json(ApiResponse::created(dto, &request_id, "咨询已发起")),
        ))
    } else {
        Ok((
            StatusCode::OK,
            Json(ApiResponse::ok(dto, &request_id, "已打开进行中的咨询")),
        ))
    }
}

/// `POST /chat/sessions/{id}/close`
pub async fn close_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .consultation
        .close(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "会话已结束")))
}

/// `POST /chat/messages`
#[derive(Deserialize)]
pub struct SendMessageBody {
    pub session_id: Uuid,
    pub body: String,
}

pub async fn send_message(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<SendMessageBody>,
) -> Result<(StatusCode, Json<ApiResponse<ConsultationMessage>>), ApiError> {
    let message = state
        .consultation
        .send(&context.user, body.session_id, &body.body)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(message, &request_id, "已发送")),
    ))
}

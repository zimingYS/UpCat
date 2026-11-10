//! AI 对话 HTTP 层：会话 CRUD + SSE 流式代理 + 反馈。
//!
//! 数据流：浏览器 → 本模块（鉴权 / 会话落库）→ Python `/internal/chat/stream`
//! → 逐块回吐 `{"chunk": "…"}`、轨迹帧 `{"meta"/"node"/"citation": …}`（执行过程卡片
//! 与向量推演实时点亮）→ 收尾 `{"message": {...}}` + `[DONE]`。
//! 事件逐块转发，前端因此能看到"逐字上屏"；Rust 不整段缓冲。

use std::convert::Infallible;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::config::AppConfig;
use crate::domain::chat::{ChatMessageRecord, ChatSessionRecord};
use crate::domain::institution::InstitutionFilter;
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::infrastructure::ai_service::TurnFrame;
use crate::state::AppState;

// ---------- DTO ----------

/// 会话 DTO（字段名对齐前端 `ChatSession`）。
#[derive(Debug, Serialize)]
pub struct ChatSessionDto {
    pub id: Uuid,
    pub title: String,
    pub updated_at: DateTime<Utc>,
    pub message_count: i32,
}

/// 引用来源 DTO（对齐前端 `ChatSource`）。
#[derive(Debug, Serialize)]
pub struct ChatSourceDto {
    pub doc_id: String,
    pub doc_name: String,
    pub clause: String,
    pub page: i32,
    pub snippet: String,
}

/// 消息 DTO（对齐前端 `ChatMessage`）。
#[derive(Debug, Serialize)]
pub struct ChatMessageDto {
    pub id: Uuid,
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<ChatSourceDto>,
    pub pending_action: Option<Value>,
    pub feedback: Option<String>,
    /// 模型来源（聊天尾巴）：`{provider,name,embedding:{provider,name}}`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ChatSessionListDto {
    pub list: Vec<ChatSessionDto>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct ChatSessionDetailDto {
    pub session: ChatSessionDto,
    pub messages: Vec<ChatMessageDto>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSessionBody {
    pub title: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChatBody {
    pub session_id: Option<Uuid>,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct FeedbackBody {
    pub message_id: Uuid,
    pub feedback: String,
    pub reason: Option<String>,
}

fn session_dto(record: ChatSessionRecord) -> ChatSessionDto {
    ChatSessionDto {
        id: record.id,
        title: record.title,
        updated_at: record.last_time,
        message_count: record.message_count,
    }
}

fn sources_of(record: &ChatMessageRecord) -> Vec<ChatSourceDto> {
    let Some(Value::Array(items)) = record.citations.as_ref() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let snippet = item.get("snippet")?.as_str()?.to_string();
            Some(ChatSourceDto {
                doc_id: item
                    .get("document_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                doc_name: item
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("未命名文档")
                    .to_string(),
                clause: item
                    .get("heading_path")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                page: 0,
                snippet,
            })
        })
        .collect()
}

fn message_dto(record: ChatMessageRecord) -> ChatMessageDto {
    ChatMessageDto {
        sources: sources_of(&record),
        id: record.id,
        role: record.role,
        content: record.content,
        pending_action: None,
        feedback: None,
        model: record.model,
        created_at: record.created_at,
    }
}

/// 组装「聊天尾巴」：对话供应商取 Python 上报值，向量供应商由本服务配置补齐。
///
/// 两段可能不是同一家（对话 DeepSeek、检索向量硅基流动），所以分开标注，
/// 让用户一眼看出「这次是谁答的」。Python 未上报时返回 `None`，前端不显示尾巴。
fn model_badge(llm: Option<Value>, config: &AppConfig) -> Option<Value> {
    let Value::Object(source) = llm? else {
        return None;
    };
    let mut badge = source;
    if !badge.contains_key("provider") || !badge.contains_key("name") {
        return None;
    }
    if !config.ai_embedding_model.trim().is_empty() && !config.ai_base_url.trim().is_empty() {
        badge.insert(
            "embedding".to_string(),
            json!({
                "provider": config.embedding_provider(),
                "name": config.ai_embedding_model,
            }),
        );
    }
    Some(Value::Object(badge))
}

/// 把上游错误码翻译成用户能理解的一句话；技术细节只进日志。
fn friendly_error(code: &str, message: &str) -> String {
    match code {
        "NOT_CONFIGURED" => {
            "AI 引擎尚未配置模型密钥（LLM_API_KEY）。请在 deploy/.env 填写后重启 ai 容器，其他功能不受影响。".to_string()
        }
        "SERVICE_UNREACHABLE" => {
            "AI 服务未启动或不可达，请检查 campuslife-ai 容器状态。".to_string()
        }
        "SERVICE_UNAUTHORIZED" => {
            "AI 服务内网令牌不匹配，请确认两侧 INTERNAL_TOKEN 一致。".to_string()
        }
        "UNAUTHORIZED" => {
            "模型密钥无效或已过期（上游返回 401），请更换 LLM_API_KEY 后重启 ai 容器。".to_string()
        }
        "BALANCE_EXHAUSTED" => {
            "模型账户余额不足（上游返回 402），请充值后重试。".to_string()
        }
        "INVALID_REQUEST" => "模型请求参数不合法，请把问题换个说法再试。".to_string(),
        "RATE_LIMITED" => "模型服务限流，请稍等片刻再问。".to_string(),
        "TIMEOUT" => "模型响应超时，请重试或把问题拆小一点。".to_string(),
        "MODEL_NOT_FOUND" => "模型名称不存在，请检查 LLM_MODEL 配置。".to_string(),
        _ => format!("生成回答失败：{message}（错误码 {code}）"),
    }
}

// ---------- 会话 ----------

/// `GET /api/v1/ai/sessions`
pub async fn list_sessions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ChatSessionListDto>>, ApiError> {
    let records = state
        .assistant
        .list_sessions(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let list: Vec<ChatSessionDto> = records.into_iter().map(session_dto).collect();
    Ok(Json(ApiResponse::ok(
        ChatSessionListDto {
            total: list.len(),
            list,
        },
        &request_id,
        "请求成功",
    )))
}

/// `POST /api/v1/ai/sessions`
pub async fn create_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<CreateSessionBody>,
) -> Result<Json<ApiResponse<ChatSessionDto>>, ApiError> {
    let record = state
        .assistant
        .create_session(&context.user, body.title.as_deref())
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        session_dto(record),
        &request_id,
        "创建成功",
    )))
}

/// `GET /api/v1/ai/sessions/{id}`
pub async fn get_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ChatSessionDetailDto>>, ApiError> {
    let (session, messages) = state
        .assistant
        .detail(&context.user, id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ChatSessionDetailDto {
            session: session_dto(session),
            messages: messages.into_iter().map(message_dto).collect(),
        },
        &request_id,
        "请求成功",
    )))
}

/// `DELETE /api/v1/ai/sessions/{id}`
pub async fn delete_session(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .assistant
        .delete_session(&context.user, id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "已删除")))
}

/// `DELETE /api/v1/ai/sessions`（清空当前用户全部会话）
pub async fn clear_sessions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<u64>>, ApiError> {
    let removed = state
        .assistant
        .clear_sessions(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(removed, &request_id, "已清空")))
}

/// `GET /api/v1/me/feedbacks`：当前用户的对话反馈列表（个人中心）。
pub async fn my_feedbacks(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<FeedbackListItemDto>>, ApiError> {
    let items = state
        .assistant
        .my_feedback(&context.user, 50)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        FeedbackListItemDto {
            items: items
                .into_iter()
                .map(|f| FeedbackItemDto {
                    message_id: f.message_id,
                    session_id: f.session_id,
                    session_title: f.session_title,
                    rating: f.rating,
                    remark: f.remark,
                    content_preview: f.content_preview,
                    created_at: f.created_at,
                })
                .collect(),
        },
        &request_id,
        "请求成功",
    )))
}

#[derive(Serialize)]
pub struct FeedbackItemDto {
    pub message_id: Uuid,
    pub session_id: Uuid,
    pub session_title: Option<String>,
    pub rating: String,
    pub remark: String,
    pub content_preview: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct FeedbackListItemDto {
    pub items: Vec<FeedbackItemDto>,
}

/// `POST /api/v1/ai/feedback`
pub async fn submit_feedback(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<FeedbackBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .assistant
        .feedback(
            &context.user,
            body.message_id,
            &body.feedback,
            body.reason.as_deref(),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "感谢反馈")))
}

// ---------- SSE ----------

/// `POST /api/v1/ai/chat/stream`
///
/// 返回 SSE：`{"chunk": "..."}` 若干帧 → `{"message": {...}}` → `[DONE]`。
/// 无论上游成功与否都会落一条助手消息，保证刷新后能看到完整对话。
pub async fn chat_stream(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<ChatBody>,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let prepared = state
        .assistant
        .prepare_turn(&context.user, body.session_id, &body.content)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let session_id = prepared.session.id;
    let user_id = context.user.user_id;
    let question = body.content.trim().to_string();
    let history: Vec<Value> = prepared
        .history
        .iter()
        .map(|item| json!({ "role": item.role, "content": item.content }))
        .collect();

    let payload = json!({
        "session_id": session_id.to_string(),
        "user_id": user_id.to_string(),
        "trace_id": request_id.as_str(),
        "content": question,
        "history": history,
    });

    // 院校卡片预查：用户提问含院校关键词时，查库生成 schools 帧（在首个 chunk 前推送）
    let schools_payload: Option<Value> = {
        let q = question.as_str();
        const KW: &[&str] = &[
            "院校",
            "大学",
            "学校",
            "211",
            "985",
            "双一流",
            "冲",
            "稳",
            "保",
            "择校",
            "考研",
        ];
        if !KW.iter().any(|kw| q.contains(kw)) {
            None
        } else {
            let level = if q.contains("211") {
                Some("211".to_string())
            } else if q.contains("985") {
                Some("985".to_string())
            } else if q.contains("双一流") {
                Some("double_first_class".to_string())
            } else {
                None
            };
            let filter = InstitutionFilter {
                keyword: None,
                province: None,
                level,
                tag: None,
                favorite_only: false,
                page: 1,
                page_size: 20,
            };
            match state.institution.list(&context.user, filter).await {
                Ok((schools, _)) if !schools.is_empty() => {
                    let arr: Vec<Value> = schools
                        .iter()
                        .map(|s| {
                            json!({
                                "id": s.id,
                                "name": s.name,
                                "level": s.level,
                                "province": s.province,
                                "city": s.city,
                                "min_rank": s.min_rank,
                                "min_rank_year": s.min_rank_year,
                                "tags": s.tags.iter().map(|t| json!({
                                    "id": t.id, "name": t.name, "slug": t.slug, "color": t.color
                                })).collect::<Vec<_>>(),
                            })
                        })
                        .collect();
                    Some(Value::Array(arr))
                }
                _ => None,
            }
        }
    };

    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(64);
    let state_for_task = state.clone();

    tokio::spawn(async move {
        let (frame_tx, mut frame_rx) = mpsc::channel::<TurnFrame>(16);
        let sse_tx = tx.clone();
        let schools_for_pump = schools_payload;
        let pump = tokio::spawn(async move {
            let mut schools_sent = false;
            while let Some(frame) = frame_rx.recv().await {
                let body = match frame {
                    TurnFrame::Chunk(text) => {
                        if !schools_sent {
                            schools_sent = true;
                            if let Some(ref schools) = schools_for_pump {
                                let s = json!({ "schools": schools }).to_string();
                                if sse_tx.send(Ok(Event::default().data(s))).await.is_err() {
                                    break;
                                }
                            }
                        }
                        json!({ "chunk": text }).to_string()
                    }
                    TurnFrame::Trace { kind, payload } => json!({ kind: payload }).to_string(),
                };
                if sse_tx.send(Ok(Event::default().data(body))).await.is_err() {
                    break;
                }
            }
        });

        let started = std::time::Instant::now();
        let outcome = state_for_task
            .ai_service
            .stream_turn(payload, &frame_tx)
            .await;
        drop(frame_tx);
        let _ = pump.await;

        let model = model_badge(outcome.model.clone(), state_for_task.config.as_ref());
        let (content, citations, success) = match outcome.error.as_ref() {
            None => (outcome.content.clone(), outcome.citations.clone(), true),
            Some((code, message)) => {
                tracing::warn!(code, message, "chat turn failed");
                let closed = code == "CLIENT_CLOSED";
                let text = if closed && !outcome.content.is_empty() {
                    // 用户主动断开：已生成的内容照常落库，不算失败
                    outcome.content.clone()
                } else {
                    friendly_error(code, message)
                };
                (text, Value::Array(Vec::new()), closed)
            }
        };

        let citations_value = match &citations {
            Value::Array(items) if items.is_empty() => None,
            other => Some(other.clone()),
        };

        let saved = match state_for_task
            .assistant
            .finish_turn(session_id, &content, citations_value, model.clone())
            .await
        {
            Ok(record) => Some(record),
            Err(err) => {
                tracing::error!(error = ?err, "failed to persist assistant message");
                None
            }
        };

        let total_ms = started.elapsed().as_millis() as i32;
        if let Err(err) = state_for_task
            .assistant
            .record_run(
                session_id,
                user_id,
                if outcome.intent.is_empty() {
                    None
                } else {
                    Some(outcome.intent.as_str())
                },
                outcome.node_stats.clone(),
                outcome.total_tokens,
                total_ms,
                success,
            )
            .await
        {
            tracing::warn!(error = ?err, "failed to record agent run");
        }

        let sources = saved.as_ref().map(sources_of).unwrap_or_default();
        let message_id = saved
            .as_ref()
            .map(|item| item.id)
            .unwrap_or_else(Uuid::new_v4);
        let created_at = saved
            .as_ref()
            .map(|item| item.created_at)
            .unwrap_or_else(Utc::now);

        let final_frame = json!({
            "message": {
                "id": message_id,
                "role": "assistant",
                "content": content,
                "sources": sources,
                "pending_action": null,
                "feedback": null,
                "model": model,
                "created_at": created_at,
            }
        })
        .to_string();
        let _ = tx.send(Ok(Event::default().data(final_frame))).await;
        let _ = tx.send(Ok(Event::default().data("[DONE]"))).await;
    });

    Ok(Sse::new(ReceiverStream::new(rx)).keep_alive(KeepAlive::default()))
}

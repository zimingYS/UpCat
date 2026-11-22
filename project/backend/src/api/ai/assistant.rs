//! AI 对话 HTTP 层：会话 CRUD + SSE 流式代理 + 反馈。
//!
//! 数据流：浏览器 → 本模块（鉴权 / 会话落库）→ Python `/internal/chat/stream`
//! → 逐块回吐 `{"chunk": "…"}`、轨迹帧 `{"meta"/"node"/"citation": …}`（执行过程卡片
//! 与向量推演实时点亮）→ 收尾 `{"message": {...}}` + `[DONE]`。
//! 事件逐块转发，前端因此能看到"逐字上屏"；Rust 不整段缓冲。

use std::convert::Infallible;

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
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
use crate::domain::job_flow::NewApplication;
use crate::domain::notification::NotificationDraft;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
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
    /// 网页来源链接（联网搜索命中时非空；知识库片段为空串）。
    #[serde(default)]
    pub url: String,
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
    /// 点踩原因（点赞时为空）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_reason: Option<String>,
    /// 模型来源（聊天尾巴）：`{provider,name,embedding:{provider,name}}`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Value>,
    /// 执行轨迹快照 `{intent, nodes, citations}`（历史消息刷新后还原执行过程卡）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<Value>,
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
    /// 智能联网搜索开关（前端输入区切换；缺省开启）。
    #[serde(default)]
    pub web_search: Option<bool>,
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
                url: item
                    .get("url")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            })
        })
        .collect()
}

/// 轨迹节点压缩：Python 侧 start/end 成对出现在 node_stats 里，
/// 这里只保留终态（end/error），同节点取最后一条并维持首次出现顺序——
/// 与前端实时流的「同节点只展示一次」口径一致。
fn compact_nodes(nodes: &[Value]) -> Vec<Value> {
    let mut order: Vec<String> = Vec::new();
    let mut by_node: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    for item in nodes {
        let Some(node) = item.get("node").and_then(Value::as_str) else {
            continue;
        };
        let status = item.get("status").and_then(Value::as_str).unwrap_or("end");
        if status == "start" {
            continue;
        }
        if !by_node.contains_key(node) {
            order.push(node.to_string());
        }
        by_node.insert(node.to_string(), item.clone());
    }
    order
        .into_iter()
        .filter_map(|key| by_node.remove(&key))
        .collect()
}

/// 历史消息的执行轨迹：库里只存 `{intent, nodes}`，引用明细在 citations 列，
/// 读出时合并成前端需要的 `{intent, nodes, citations}`，不重复落库。
fn trace_of(record: &ChatMessageRecord) -> Option<Value> {
    let mut trace = record.trace.clone()?;
    let citations = record
        .citations
        .clone()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    if let Value::Object(map) = &mut trace {
        // 待确认动作单独作为 DTO 字段返回，不混进执行过程卡的轨迹数据
        map.remove("pending_action");
        if let Some(Value::Array(nodes)) = map.get("nodes") {
            let compact = Value::Array(compact_nodes(nodes));
            map.insert("nodes".to_string(), compact);
        }
        map.entry("citations").or_insert(citations);
    }
    Some(trace)
}

/// 历史消息里未处理的动作卡片：随 `trace` 快照落库，确认/取消后由后端移除。
fn pending_action_of(record: &ChatMessageRecord) -> Option<Value> {
    record
        .trace
        .as_ref()
        .and_then(|trace| trace.get("pending_action"))
        .filter(|value| !value.is_null())
        .cloned()
}

/// 从岗位匹配引用生成「确认投递」卡片。
///
/// 只有 AI 真的检索到可投递岗位时才生成动作，避免给出无法执行的假按钮；
/// `job_id` 由后端 `/ai/confirm` 再经 `job_flow.apply` 校验（职位存在、重复投递等）。
fn action_from_citations(citations: &Value) -> Option<Value> {
    let job = citations.as_array()?.iter().find(|item| {
        item.get("category").and_then(Value::as_str) == Some("job")
            && item
                .get("job_id")
                .and_then(Value::as_str)
                .is_some_and(|id| Uuid::parse_str(id).is_ok())
    })?;
    let job_id = job.get("job_id")?.as_str()?;
    let company = job.get("company").and_then(Value::as_str).unwrap_or("");
    let title = job
        .get("job_title")
        .and_then(Value::as_str)
        .unwrap_or("该岗位");
    Some(json!({
        "action_type": "apply_job",
        "action_label": "确认投递",
        "summary": format!("将为你投递「{company} · {title}」，确认后可在「我的申请」查看进度"),
        "fields": [
            { "key": "job_id", "label": "岗位", "value": job_id },
            { "key": "company", "label": "企业", "value": company },
            { "key": "job_title", "label": "职位", "value": title },
        ]
    }))
}

fn message_dto(record: ChatMessageRecord) -> ChatMessageDto {
    let pending_action = pending_action_of(&record);
    let trace = trace_of(&record);
    let feedback = record.feedback.clone();
    let feedback_reason = record.feedback_reason.clone();
    ChatMessageDto {
        sources: sources_of(&record),
        id: record.id,
        role: record.role,
        content: record.content,
        pending_action,
        feedback,
        feedback_reason,
        model: record.model,
        trace,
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
/// 面向学生的降级文案（D-05）：只说怎么办，不暴露容器名 / 配置键 / 内部拓扑；
/// 技术细节（上游错误码原文）由调用点 tracing 留档，供管理员排查。
fn friendly_error(code: &str, _message: &str) -> String {
    match code {
        "NOT_CONFIGURED" => {
            "AI 助手暂不可用（模型服务尚未配置），请联系管理员开通，其他功能不受影响。".to_string()
        }
        "SERVICE_UNREACHABLE" => {
            "AI 助手暂不可用，服务连接失败，请稍后再试或联系管理员。".to_string()
        }
        "SERVICE_UNAUTHORIZED" => "AI 助手暂不可用，服务配置异常，请联系管理员。".to_string(),
        "UNAUTHORIZED" => "AI 助手暂不可用，模型凭证失效，请联系管理员。".to_string(),
        "BALANCE_EXHAUSTED" => "AI 助手暂不可用，模型额度不足，请联系管理员充值。".to_string(),
        "INVALID_REQUEST" => "这个问题我暂时处理不了，请换个说法再试试。".to_string(),
        "RATE_LIMITED" => "提问太频繁了，请稍等片刻再问。".to_string(),
        "TIMEOUT" => "AI 响应超时，请重试，或把问题拆小一点。".to_string(),
        "MODEL_NOT_FOUND" => "AI 助手暂不可用，模型配置异常，请联系管理员。".to_string(),
        _ => "生成回答失败，请稍后再试；若持续出现，请联系管理员。".to_string(),
    }
}

// ---------- 首页候选问题 ----------

/// `GET /api/v1/ai/suggestions` 查询参数：`refresh=true` 跳过缓存（前端「换一批」）。
#[derive(Debug, Deserialize, Default)]
pub struct SuggestionsQuery {
    #[serde(default)]
    pub refresh: bool,
}

/// 首页候选问题（4 张卡片 + 4 个胶囊由前端各取一半）。
#[derive(Debug, Serialize)]
pub struct SuggestionsDto {
    pub items: Vec<String>,
}

/// `GET /api/v1/ai/suggestions`（受保护）：按用户画像 + 近期提问生成候选问题。
///
/// 生成失败自动回落模板池，接口本身不返回错误——空态页永远有内容可用。
pub async fn suggestions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<SuggestionsQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<SuggestionsDto>>, ApiError> {
    let items = state
        .suggestion
        .suggest(
            context.user.user_id,
            context.profile.as_ref(),
            query.refresh,
        )
        .await;
    Ok(Json(ApiResponse::ok(
        SuggestionsDto { items },
        &request_id,
        "请求成功",
    )))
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

/// `GET /api/v1/admin/feedback/stats`（仅管理员）：全站反馈效果评估聚合。
pub async fn admin_feedback_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<crate::domain::chat::FeedbackStats>>, ApiError> {
    let stats = state
        .assistant
        .admin_feedback_stats(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(stats, &request_id, "请求成功")))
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

// ---------- 待确认动作 ----------

#[derive(Debug, Deserialize)]
pub struct ConfirmActionBody {
    pub message_id: Uuid,
    pub confirmed: bool,
    /// 动作类型；缺省按 `apply_job` 处理，兼容只传两个字段的旧前端。
    #[serde(default)]
    pub action_type: Option<String>,
    /// 卡片 fields 里的岗位 ID，由后端再次校验职位有效性与重复投递。
    #[serde(default)]
    pub job_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct ConfirmActionDto {
    /// 确认投递时返回新投递记录 ID；取消时为 `null`。
    pub application_id: Option<Uuid>,
    pub message: String,
}

/// `POST /api/v1/ai/confirm`
///
/// 真实执行动作：确认后创建一条投递记录 + 通知管理员，取消则只清卡片。
/// 先校验 message_id 归属，避免借用他人消息触发自己账号下的业务写入。
pub async fn confirm_action(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<ConfirmActionBody>,
) -> Result<Json<ApiResponse<ConfirmActionDto>>, ApiError> {
    state
        .assistant
        .ensure_owned_assistant_message(&context.user, body.message_id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    if !body.confirmed {
        state.assistant.clear_pending_action(body.message_id).await;
        return Ok(Json(ApiResponse::ok(
            ConfirmActionDto {
                application_id: None,
                message: "已取消".to_string(),
            },
            &request_id,
            "已取消",
        )));
    }

    if body.action_type.as_deref().unwrap_or("apply_job") != "apply_job" {
        return Err(AppError::validation("暂不支持该动作类型").into_api(request_id));
    }
    let job_id = body
        .job_id
        .ok_or_else(|| AppError::validation("缺少岗位 ID").into_api(request_id.clone()))?;

    // AI 动作卡片不提供简历选择项，统一用学生的主简历兜底。
    // `applications.resume_id` 在库中是 NOT NULL，留空会直接撞约束报 500，
    // 因此这里必须先取到一份简历；一份都没有时给出可读提示而不是内部错误。
    let resumes = state
        .resume
        .list_mine(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let resume_id = resumes
        .iter()
        .find(|item| item.is_primary)
        .or_else(|| resumes.first())
        .map(|item| item.id)
        .ok_or_else(|| {
            AppError::business_rule_violation("请先在「我的简历」中创建或上传一份简历，再进行投递")
                .into_api(request_id.clone())
        })?;

    let application_id = state
        .job_flow
        .apply(
            &context.user,
            NewApplication {
                job_id,
                resume_id: Some(resume_id),
                cover_letter: None,
            },
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    state
        .notification
        .notify_role(
            "admin",
            NotificationDraft {
                user_id: None,
                kind: "job".to_string(),
                title: "收到新的职位投递".to_string(),
                content: format!(
                    "{} 通过 AI 动作卡片投递了新职位，请到「招聘信息 · 投递处理」跟进",
                    context.user.username
                ),
                link: Some("/admin/jobs".to_string()),
            },
            "application.submitted",
            json!({ "application_id": application_id, "job_id": job_id }),
        )
        .await;
    state.assistant.clear_pending_action(body.message_id).await;

    Ok(Json(ApiResponse::ok(
        ConfirmActionDto {
            application_id: Some(application_id),
            message: "投递已提交，进展可在「我的申请」中查看".to_string(),
        },
        &request_id,
        "动作已确认",
    )))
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

    // 用户上下文令牌（§10.7）：只带 uid/roles/exp，Python 原样透传给内网工具，
    // 工具验签后只认令牌里的 uid —— body 里不再传裸 user_id，避免越权读他人数据。
    let roles: Vec<String> = context
        .user
        .role_names()
        .into_iter()
        .map(str::to_string)
        .collect();
    let context_token = crate::application::context_token::sign(
        state.config.internal_token.trim(),
        &user_id.to_string(),
        &roles,
        state.config.context_token_ttl_seconds,
        request_id.as_str(),
    );

    let payload = json!({
        "session_id": session_id.to_string(),
        "trace_id": request_id.as_str(),
        "content": question,
        "history": history,
        "web_search": body.web_search.unwrap_or(true),
        "context_token": context_token,
        "roles": roles,
    });

    // 院校卡片不再走「关键词预查 + 常驻按钮」：问院校/分数线时由 AI 图的
    // school_search 节点按需检索（/internal/tools/schools），结果作为 citation
    // 下发并在前端抽屉展示——没问到院校就不产生任何院校数据，也不占卡片空间。

    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(64);
    let state_for_task = state.clone();

    tokio::spawn(async move {
        let (frame_tx, mut frame_rx) = mpsc::channel::<TurnFrame>(16);
        let sse_tx = tx.clone();
        let pump = tokio::spawn(async move {
            while let Some(frame) = frame_rx.recv().await {
                let body = match frame {
                    TurnFrame::Chunk(text) => json!({ "chunk": text }).to_string(),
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

        // 命中岗位引用时生成一张待确认动作卡片，随轨迹快照落库。
        // 没有岗位就不生成：前端因此不会出现「点了却什么都没发生」的按钮。
        let pending_action = action_from_citations(&citations);

        // 轨迹存 {intent, nodes, pending_action?}：引用明细已在 citations 列避免双写，
        // 历史消息读取时由 trace_of 合并回来（见 ChatMessageDto）。
        let mut trace_core = json!({
            "intent": outcome.intent.clone(),
            "nodes": compact_nodes(
                outcome.node_stats.as_array().map(Vec::as_slice).unwrap_or(&[])
            ),
        });
        if let (Some(action), Value::Object(map)) = (&pending_action, &mut trace_core) {
            map.insert("pending_action".to_string(), action.clone());
        }

        let saved = match state_for_task
            .assistant
            .finish_turn(
                session_id,
                &content,
                citations_value,
                model.clone(),
                Some(trace_core.clone()),
            )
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

        // 实时收尾帧带上完整轨迹（含引用），前端用它与内存中的 trace 对齐。
        let mut trace_frame = trace_core;
        if let Value::Object(map) = &mut trace_frame {
            map.remove("pending_action");
            map.insert("citations".to_string(), citations.clone());
        }

        let final_frame = json!({
            "message": {
                "id": message_id,
                "role": "assistant",
                "content": content,
                "sources": sources,
                "pending_action": pending_action.unwrap_or(Value::Null),
                "feedback": null,
                "model": model,
                "trace": trace_frame,
                "created_at": created_at,
            }
        })
        .to_string();
        let _ = tx.send(Ok(Event::default().data(final_frame))).await;
        let _ = tx.send(Ok(Event::default().data("[DONE]"))).await;
    });

    Ok(Sse::new(ReceiverStream::new(rx)).keep_alive(KeepAlive::default()))
}

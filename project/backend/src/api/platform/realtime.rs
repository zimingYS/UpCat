//! 实时通信 API：WebSocket 通知通道 + 连接票据 + 管理员全员广播。
//!
//! 鉴权两段式（避免把 Bearer 令牌放进 URL）：
//!
//! 1. 已登录用户 `POST /api/v1/ws/ticket` 用 `Authorization` 换一张**一次性票据**；
//! 2. 浏览器用 `GET /api/v1/ws/notifications?ticket=...` 建连，服务端兑换后立即作废。
//!
//! 线上帧（JSON 文本，见 `docs/contract/02-事件契约.md` §8）：
//! `{type, event_id, seq, ts, payload}`；`hello` / `pong` / `lagged` 为通道自身帧。
//!
//! 事件只做「有事发生」的提示，客户端收到后重拉 `/notifications` 取权威数据。

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Extension, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::notification::BroadcastSpec;
use crate::domain::user::CurrentUser;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::infrastructure::realtime::NotificationHub;
use crate::state::AppState;

/// 客户端心跳超时：90 秒收不到任何帧即判定掉线（与契约 §8.4 一致）。
const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(90);

/// 票据 TTL（秒），同时用于响应体 `expires_in`。
pub const WS_TICKET_TTL_SECONDS: u64 = 60;

#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// 一次性连接票据（`POST /ws/ticket` 获取）。
    pub ticket: Option<String>,
}

/// 连接票据响应。
#[derive(Debug, Serialize)]
pub struct WsTicketDto {
    pub ticket: String,
    pub expires_in: u64,
}

/// 广播请求体。
#[derive(Debug, Deserialize)]
pub struct BroadcastBody {
    pub title: String,
    pub content: String,
    pub link: Option<String>,
}

/// 广播结果：命中的账号数。
#[derive(Debug, Serialize)]
pub struct BroadcastResultDto {
    pub reached: i64,
}

/// `POST /api/v1/ws/ticket` —— 登录用户换取一次性连接票据。
pub async fn issue_ws_ticket(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<WsTicketDto>>, ApiError> {
    let (ticket, expires_in) = state.ws_tickets.issue(context.user);
    Ok(Json(ApiResponse::ok(
        WsTicketDto { ticket, expires_in },
        &request_id,
        "票据已签发",
    )))
}

/// `GET /api/v1/ws/notifications?ticket=...`
pub async fn notifications_ws(
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let request_id = RequestId::generate();
    let ticket = query
        .ticket
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| AppError::unauthorized("缺少连接票据").into_api(request_id.clone()))?;

    let user = state
        .ws_tickets
        .redeem(ticket)
        .ok_or_else(|| AppError::unauthorized("连接票据无效或已过期").into_api(request_id))?;

    // 连接建立时先给一次权威未读数，前端无需额外请求即可对账。
    let unread = state.notification.unread_count(&user).await.unwrap_or(0);
    let hub = state.hub.clone();
    Ok(ws.on_upgrade(move |socket| handle_socket(socket, hub, user, unread)))
}

/// 连接生命周期：先发 `hello`，之后转发**与本用户相关**的事件；同时处理 ping/close。
async fn handle_socket(
    mut socket: WebSocket,
    hub: Arc<NotificationHub>,
    user: CurrentUser,
    unread: i64,
) {
    let mut rx = hub.subscribe();
    let mut seq: u64 = 0;

    let hello = json!({
        "type": "hello",
        "event_id": Uuid::new_v4().to_string(),
        "seq": seq,
        "ts": Utc::now(),
        "payload": {
            "user_id": user.user_id,
            "online": hub.subscriber_count(),
            "unread": unread,
        },
    });
    if socket
        .send(Message::Text(hello.to_string().into()))
        .await
        .is_err()
    {
        return;
    }

    loop {
        tokio::select! {
            event = rx.recv() => match event {
                Ok(event) => {
                    // 定向事件只投递给收件人；广播事件（recipient=None）所有人可见。
                    if !event.visible_to(user.user_id) {
                        continue;
                    }
                    seq += 1;
                    let Ok(payload) = serde_json::to_string(&event.envelope(seq)) else { continue };
                    if socket.send(Message::Text(payload.into())).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(skipped)) => {
                    // 客户端处理慢被丢弃事件：告知重拉，不中断连接。
                    seq += 1;
                    let notice = json!({
                        "type": "lagged",
                        "event_id": Uuid::new_v4().to_string(),
                        "seq": seq,
                        "ts": Utc::now(),
                        "payload": { "skipped": skipped },
                    });
                    let _ = socket.send(Message::Text(notice.to_string().into())).await;
                }
                Err(RecvError::Closed) => break,
            },
            incoming = tokio::time::timeout(HEARTBEAT_TIMEOUT, socket.recv()) => match incoming {
                Ok(Some(Ok(Message::Text(text)))) if is_ping(text.as_str()) => {
                    let pong = json!({ "type": "pong", "ts": Utc::now() });
                    let _ = socket.send(Message::Text(pong.to_string().into())).await;
                }
                Ok(Some(Ok(Message::Close(_)))) | Ok(None) | Ok(Some(Err(_))) => break,
                // 超时未收到任何帧：连接可能已被网络设备断开，主动回收。
                Err(_) => break,
                _ => {}
            },
        }
    }
}

/// 兼容 `ping` 纯文本与 `{"type":"ping"}` 两种心跳写法。
fn is_ping(text: &str) -> bool {
    let text = text.trim();
    text == "ping"
        || serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|value| {
                value
                    .get("type")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .is_some_and(|kind| kind == "ping")
}

/// `POST /api/v1/admin/notifications/broadcast` —— 仅管理员。
pub async fn broadcast_notification(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<BroadcastBody>,
) -> Result<(StatusCode, Json<ApiResponse<BroadcastResultDto>>), ApiError> {
    if body.title.trim().is_empty() {
        return Err(AppError::validation("通知标题不能为空").into_api(request_id));
    }
    if body.content.trim().is_empty() {
        return Err(AppError::validation("通知内容不能为空").into_api(request_id));
    }

    let spec = BroadcastSpec {
        title: body.title.trim().to_string(),
        content: body.content.trim().to_string(),
        link: body.link.filter(|l| !l.trim().is_empty()),
    };
    let reached = state
        .notification
        .broadcast(&context.user, spec)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(
            BroadcastResultDto { reached },
            &request_id,
            "通知已发送",
        )),
    ))
}

/// 通道工具单测：心跳识别与广播可见性。
#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::realtime::RealtimeEvent;

    #[test]
    fn recognises_both_ping_shapes() {
        assert!(is_ping("ping"));
        assert!(is_ping(" {\"type\":\"ping\"} "));
        assert!(!is_ping("pong"));
        assert!(!is_ping("{\"type\":\"pong\"}"));
    }

    #[test]
    fn broadcast_event_is_visible_to_everyone() {
        let event = RealtimeEvent::broadcast("notification.created", json!({"title": "公告"}));
        assert!(event.visible_to(Uuid::new_v4()));
    }
}

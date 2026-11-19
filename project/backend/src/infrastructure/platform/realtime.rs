//! 进程内实时事件总线（WebSocket 通知通道的广播源）。
//!
//! 为什么不用 Redis Pub/Sub：当前是单实例部署，进程内 `broadcast` 零外部依赖；
//! 多实例横向扩展时把 `publish` 换成 Redis Pub/Sub（按 `ws:{user_id}` 分频道）即可，
//! 订阅侧与事件结构不变。
//!
//! 语义：通道只做「有事发生」的提示，客户端收到后自行拉 `/notifications` 取权威数据
//! （含未读数），因此丢一两条事件不影响最终一致性。
//!
//! 定向：`recipient = Some(user_id)` 只投递给该用户的连接；`None` 为全员广播。
//! 事件在单个通道上流转、由连接侧过滤，因此几十人量级的群发仍是 O(1) 次发布。

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use tokio::sync::broadcast;
use uuid::Uuid;

/// 广播容量：慢客户端积压超过该值会被丢弃（`RecvError::Lagged`），客户端据此重拉。
const CHANNEL_CAPACITY: usize = 512;

/// 推送给客户端的一条实时事件（线上信封见 [`RealtimeEvent::envelope`]）。
#[derive(Debug, Clone, Serialize)]
pub struct RealtimeEvent {
    /// 事件类型：`notification.created` / `job.published` / `resume.reviewed` / `unread.changed`
    #[serde(rename = "type")]
    pub event_type: String,
    /// 全局唯一事件 id（uuid v4），前端按它去重。
    pub event_id: String,
    pub ts: DateTime<Utc>,
    /// 业务载荷：随 `type` 变化，前端不得依赖其中字段做状态判断。
    pub payload: Value,
    /// 收件人；`None` 表示全员广播。不下发到线上信封。
    #[serde(skip)]
    pub recipient: Option<Uuid>,
}

impl RealtimeEvent {
    /// 全员广播事件（管理员公告）。
    pub fn broadcast(event_type: impl Into<String>, payload: Value) -> Self {
        Self::build(event_type, payload, None)
    }

    /// 定向事件（只投递给某个用户的在线连接）。
    pub fn to_user(user_id: Uuid, event_type: impl Into<String>, payload: Value) -> Self {
        Self::build(event_type, payload, Some(user_id))
    }

    fn build(event_type: impl Into<String>, payload: Value, recipient: Option<Uuid>) -> Self {
        Self {
            event_type: event_type.into(),
            event_id: Uuid::new_v4().to_string(),
            ts: Utc::now(),
            payload,
            recipient,
        }
    }

    /// 该事件是否应投递给这个用户。
    pub fn visible_to(&self, user_id: Uuid) -> bool {
        self.recipient.is_none_or(|recipient| recipient == user_id)
    }

    /// 线上信封：`{type,event_id,seq,ts,payload}`（`seq` 为单连接递增序号）。
    pub fn envelope(&self, seq: u64) -> Value {
        serde_json::json!({
            "type": self.event_type,
            "event_id": self.event_id,
            "seq": seq,
            "ts": self.ts,
            "payload": self.payload,
        })
    }
}

#[derive(Clone)]
pub struct NotificationHub {
    tx: broadcast::Sender<RealtimeEvent>,
}

impl NotificationHub {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(CHANNEL_CAPACITY);
        Self { tx }
    }

    /// 订阅事件流（每个 WebSocket 连接订阅一次）。
    pub fn subscribe(&self) -> broadcast::Receiver<RealtimeEvent> {
        self.tx.subscribe()
    }

    /// 广播；无订阅者时 `send` 返回 Err，属正常情况，忽略即可。
    pub fn publish(&self, event: RealtimeEvent) {
        let _ = self.tx.send(event);
    }

    /// 当前在线订阅数（健康检查/监控用）。
    pub fn subscriber_count(&self) -> usize {
        self.tx.receiver_count()
    }
}

impl Default for NotificationHub {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn publish_reaches_subscribers_and_counts_them() {
        let hub = NotificationHub::new();
        let mut rx = hub.subscribe();
        assert_eq!(hub.subscriber_count(), 1);

        hub.publish(RealtimeEvent::broadcast(
            "notification.created",
            json!({"title": "系统维护", "content": "周日晚停机 30 分钟"}),
        ));

        let event = rx.recv().await.expect("应收到广播事件");
        assert_eq!(event.event_type, "notification.created");
        assert!(event.visible_to(Uuid::new_v4()), "全员事件对任何人可见");
    }

    #[tokio::test]
    async fn publish_without_subscribers_is_noop() {
        let hub = NotificationHub::new();
        hub.publish(RealtimeEvent::broadcast(
            "notification.created",
            json!({ "title": "无人订阅" }),
        ));
        assert_eq!(hub.subscriber_count(), 0);
    }

    #[test]
    fn targeted_event_only_visible_to_recipient() {
        let student = Uuid::new_v4();
        let other = Uuid::new_v4();
        let event =
            RealtimeEvent::to_user(student, "resume.reviewed", json!({"result": "approved"}));

        assert!(event.visible_to(student));
        assert!(!event.visible_to(other));
    }

    #[test]
    fn envelope_carries_seq_and_skips_recipient() {
        let user = Uuid::new_v4();
        let event = RealtimeEvent::to_user(user, "job.published", json!({"job_id": "j1"}));
        let wire = event.envelope(7);

        assert_eq!(wire["type"], "job.published");
        assert_eq!(wire["seq"], 7);
        assert_eq!(wire["payload"]["job_id"], "j1");
        assert!(wire.get("recipient").is_none(), "收件人不下发到线上");
        assert_eq!(wire["event_id"], event.event_id);
    }

    #[test]
    fn each_event_gets_a_unique_id() {
        let a = RealtimeEvent::broadcast("notification.created", json!({}));
        let b = RealtimeEvent::broadcast("notification.created", json!({}));
        assert_ne!(a.event_id, b.event_id);
    }
}

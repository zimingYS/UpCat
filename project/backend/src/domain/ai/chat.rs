//! 对话域：会话、消息与智能体运行记录（只读写既有表，不新增迁移）。
//!
//! 表来源：
//! - `chat_sessions` / `chat_messages`（0007、0010）
//! - `agent_runs`（0010，`node_stats` 存节点耗时数组）
//! - `chat_feedbacks`（0020，一条消息一人一票的点赞/点踩）
//!
//! 分工：**Python 只产出事件流，不写表**；落库全部由本域的用例完成。

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 会话标题上限（超出截断，避免侧边栏撑破）。
pub const MAX_TITLE_CHARS: usize = 40;
/// 单条提问上限（与 Python 侧 `CHAT_MAX_INPUT_CHARS` 保持一致）。
pub const MAX_CONTENT_CHARS: usize = 2000;
/// 回传给模型的历史条数上限。
pub const HISTORY_LIMIT: i64 = 8;

/// 会话记录。
#[derive(Debug, Clone)]
pub struct ChatSessionRecord {
    pub id: Uuid,
    pub title: String,
    pub message_count: i32,
    pub last_time: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// 消息记录。
#[derive(Debug, Clone)]
pub struct ChatMessageRecord {
    pub id: Uuid,
    pub role: String,
    pub content: String,
    pub citations: Option<Value>,
    /// 模型来源（仅助手消息有值，见迁移 0022）。
    pub model: Option<Value>,
    /// 执行轨迹快照 `{intent, nodes}`（仅助手消息有值，见迁移 0030）。
    pub trace: Option<Value>,
    /// 当前用户的点赞/点踩（`chat_feedbacks` 左连接带回，刷新页面不丢状态）。
    pub feedback: Option<String>,
    /// 点踩原因，与 `feedback` 同源。
    pub feedback_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 追加消息的输入。
pub struct NewChatMessage<'a> {
    pub session_id: Uuid,
    pub role: &'a str,
    pub content: &'a str,
    pub citations: Option<Value>,
    pub tokens: Option<i32>,
    /// 回答由哪个供应商/模型产出；用户消息传 `None`。
    pub model: Option<Value>,
    /// 执行轨迹快照；用户消息传 `None`。
    pub trace: Option<Value>,
}

/// 一次智能体运行的记账数据（`agent_runs`）。
pub struct AgentRunInsert<'a> {
    pub session_id: Uuid,
    pub user_id: Uuid,
    pub intent: Option<&'a str>,
    pub graph_version: &'a str,
    pub node_stats: Value,
    pub total_tokens: i32,
    pub total_cost_ms: i32,
    /// `success` / `failed`
    pub status: &'a str,
}

/// 会话与消息仓储。
/// 用户的对话反馈记录（个人中心「反馈记录」用）。
#[derive(Debug, Clone, Serialize)]
pub struct ChatFeedbackRecord {
    pub message_id: Uuid,
    pub session_id: Uuid,
    pub session_title: Option<String>,
    pub rating: String,
    pub remark: String,
    /// 消息内容摘要（截断到 ~120 字）。
    pub content_preview: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 按天反馈计数（效果评估趋势图）。
#[derive(Debug, Clone, Serialize)]
pub struct FeedbackDayCount {
    /// `YYYY-MM-DD`。
    pub day: String,
    pub likes: i64,
    pub dislikes: i64,
}

/// 差评原因聚合（效果评估「改进方向」）。
#[derive(Debug, Clone, Serialize)]
pub struct FeedbackRemarkCount {
    pub remark: String,
    pub count: i64,
}

/// 反馈效果评估聚合（管理端「效果评估」面板）。
#[derive(Debug, Clone, Default, Serialize)]
pub struct FeedbackStats {
    pub total: i64,
    pub likes: i64,
    pub dislikes: i64,
    /// 满意度 = likes / total（0~1；无数据为 0）。
    pub satisfaction: f64,
    /// 近 7 / 30 天反馈量。
    pub last_7d: i64,
    pub last_30d: i64,
    /// 近 30 天按天趋势（升序）。
    pub daily: Vec<FeedbackDayCount>,
    /// 差评原因 Top（remark 非空，按次数降序，最多 10 条）。
    pub top_remarks: Vec<FeedbackRemarkCount>,
}

#[async_trait::async_trait]
pub trait ChatRepo: Send + Sync {
    /// 全站反馈效果聚合（管理端「效果评估」）。
    async fn feedback_stats(&self) -> RepoResult<super::chat::FeedbackStats>;
    /// 当前用户的反馈列表（含会话标题与消息摘要）。
    async fn list_feedback(&self, user_id: Uuid, limit: i64)
    -> RepoResult<Vec<ChatFeedbackRecord>>;
    async fn list_sessions(&self, user_id: Uuid) -> RepoResult<Vec<ChatSessionRecord>>;
    async fn create_session(&self, user_id: Uuid, title: &str) -> RepoResult<ChatSessionRecord>;
    /// 带归属校验：只返回属于该用户的会话。
    async fn find_session(
        &self,
        user_id: Uuid,
        session_id: Uuid,
    ) -> RepoResult<Option<ChatSessionRecord>>;
    async fn delete_session(&self, user_id: Uuid, session_id: Uuid) -> RepoResult<()>;
    /// 返回删除条数（没有会话时返回 0，不报错）。
    async fn delete_all_sessions(&self, user_id: Uuid) -> RepoResult<u64>;
    /// 按时间升序返回最近 `limit` 条消息。
    async fn messages(&self, session_id: Uuid, limit: i64) -> RepoResult<Vec<ChatMessageRecord>>;
    async fn append_message(&self, message: &NewChatMessage<'_>) -> RepoResult<ChatMessageRecord>;
    /// `title` 为 Some 时重命名；`inc` 为消息计数增量。
    async fn touch_session(
        &self,
        session_id: Uuid,
        title: Option<&str>,
        inc: i32,
    ) -> RepoResult<()>;
    async fn record_run(&self, run: &AgentRunInsert<'_>) -> RepoResult<()>;
    /// 反馈：校验消息归属后写 `feedbacks`（`rating` 取 like / dislike）。
    async fn record_feedback(
        &self,
        user_id: Uuid,
        message_id: Uuid,
        rating: &str,
        remark: &str,
    ) -> RepoResult<()>;
    /// 助手消息的会话归属（动作确认时防越权借用他人 message_id）。
    async fn assistant_message_owner(&self, message_id: Uuid) -> RepoResult<Option<Uuid>>;
    /// 动作确认/取消后从轨迹快照里移除卡片，避免刷新页面重复出现。
    async fn clear_pending_action(&self, message_id: Uuid) -> RepoResult<()>;
    /// 跨会话取该用户最近 `limit` 条提问（AI 推荐候选问题时做个性化与避重）。
    async fn recent_questions(&self, user_id: Uuid, limit: i64) -> RepoResult<Vec<String>>;
}

/// 标题归一化：去换行、压缩空白、截断到 `MAX_TITLE_CHARS`。
pub fn normalize_title(raw: &str) -> String {
    let flattened: String = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string();
    if flattened.is_empty() {
        return "新对话".to_string();
    }
    flattened.chars().take(MAX_TITLE_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_falls_back_when_blank() {
        assert_eq!(normalize_title("   \n "), "新对话");
    }

    #[test]
    fn title_is_flattened_and_truncated() {
        let raw = format!("第一行\n第二行   {}", "长".repeat(60));
        let title = normalize_title(&raw);
        assert!(!title.contains('\n'));
        assert!(title.chars().count() <= MAX_TITLE_CHARS);
        assert!(title.starts_with("第一行 第二行"));
    }
}

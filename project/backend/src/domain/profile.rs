//! 个人中心领域：对话历史与反馈记录实体 + 仓储端口。
//!
//! 设计定位：按用户隔离的只读历史查询；无写路径（写入由聊天/反馈流程另行承载）。
//! `feedbacks.created_at` 在对外契约中投影为 `time`。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 对话历史（对齐前端契约 `ChatSession`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatSession {
    pub id: Uuid,
    pub title: String,
    pub message_count: i32,
    pub last_time: DateTime<Utc>,
}

/// 反馈记录（对齐前端契约 `FeedbackItem`；`time` 来自 `feedbacks.created_at`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackItem {
    pub id: Uuid,
    pub question: String,
    pub rating: String,
    pub remark: String,
    pub time: DateTime<Utc>,
}

/// 个人历史仓储端口（只读，按用户隔离）。
#[async_trait]
pub trait ProfileRepo: Send + Sync {
    /// 取本人最近对话历史（至多 50 条，按 `last_time` 倒序）。
    async fn list_chats(&self, user_id: Uuid) -> RepoResult<Vec<ChatSession>>;
    /// 取本人最近反馈记录（至多 50 条，按 `created_at` 倒序）。
    async fn list_feedbacks(&self, user_id: Uuid) -> RepoResult<Vec<FeedbackItem>>;
}
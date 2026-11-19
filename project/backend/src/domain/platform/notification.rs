//! 通知领域模型与仓储端口。
//!
//! 通知按 `user_id` 隔离：每个用户拥有独立的通知流，未读数仅统计本人。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 单条通知（领域实体）。
#[derive(Debug, Clone, Serialize)]
pub struct NotificationItem {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(rename = "type")]
    pub r#type: String,
    pub title: String,
    pub content: String,
    pub is_read: bool,
    pub link: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 通知列表查询结果（含分页列表、总数与未读数）。
#[derive(Debug, Clone, Serialize)]
pub struct NotificationListResult {
    pub list: Vec<NotificationItem>,
    pub total: i64,
    pub unread_count: i64,
}

/// 通知列表过滤参数（分页 + 可选类型/已读过滤）。
pub struct NotificationFilter {
    pub r#type: Option<String>,
    pub is_read: Option<bool>,
    pub page: u32,
    pub page_size: u32,
}

/// 广播通知内容（管理员一次性发给全部启用账号）。
#[derive(Debug, Clone)]
pub struct BroadcastSpec {
    pub title: String,
    pub content: String,
    pub link: Option<String>,
}

/// 待写入的一条通知。
///
/// `user_id` 为 `None` 表示「按角色群发」（如职位上架写给学生），由仓储解析收件人；
/// 单发时必填。
#[derive(Debug, Clone)]
pub struct NotificationDraft {
    pub user_id: Option<Uuid>,
    /// 列表分类：`system` / `resume` / `job`（前端按此分图标/筛选）。
    pub kind: String,
    pub title: String,
    pub content: String,
    pub link: Option<String>,
}

/// 通知仓储端口：按用户隔离的列表查询、标记已读与全员广播。
#[async_trait]
pub trait NotificationRepo: Send + Sync {
    /// 按用户分页查询通知；`unread_count` 为该用户全部未读数（不受 filter 影响）。
    async fn list_by_user(
        &self,
        user_id: Uuid,
        filter: &NotificationFilter,
    ) -> RepoResult<NotificationListResult>;
    /// 标记单条通知已读；返回是否有行被更新（false 表示不存在/已读/越权）。
    async fn mark_read(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool>;
    /// 向全部启用账号写入一条通知，返回写入行数。
    async fn broadcast(&self, spec: &BroadcastSpec) -> RepoResult<i64>;
    /// 写入单条通知，返回通知 id。
    async fn create(&self, draft: &NotificationDraft) -> RepoResult<Uuid>;
    /// 按角色群发（只发给启用账号），返回每条通知的 `(收件人, 通知 id)`。
    async fn create_for_role(
        &self,
        role: &str,
        draft: &NotificationDraft,
    ) -> RepoResult<Vec<(Uuid, Uuid)>>;
    /// 未读数（未读数对账用，只统计本人）。
    async fn unread_count(&self, user_id: Uuid) -> RepoResult<i64>;
}

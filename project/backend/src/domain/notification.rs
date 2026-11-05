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

/// 通知仓储端口：按用户隔离的列表查询与标记已读。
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
}
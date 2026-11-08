//! 通知领域模型与仓储端口。
//!
//! 通知按 `user_id` 隔离：每个用户拥有独立的通知流，未读数仅统计本人。

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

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

pub use crate::domain::ports::NotificationRepo;

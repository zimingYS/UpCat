//! 首页聚合与管理台工作台的领域值对象。

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// 首页个人信息（承载空值语义）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DashboardProfile {
    pub display_name: Option<String>,
    pub school_name: Option<String>,
}

/// 管理员工作台统计卡片（全库口径，权限由用例校验）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AdminStats {
    pub doc_total: i64,
    pub chunk_count: i64,
    pub pending_review: i64,
    pub qa_count: i64,
}

/// 最近入库文档（管理端工作台展示）。
#[derive(Debug, Clone)]
pub struct AdminRecentDoc {
    pub id: Uuid,
    pub title: String,
    pub publish_status: String,
    pub created_at: DateTime<Utc>,
}

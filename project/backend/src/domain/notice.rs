//! 通知公告领域模型与端口。
//!
//! "为什么"：通知以 `school_id` 为隔离粒度，`is_read` 由 `notice_reads` 关联当前用户得出；
//! `"已读"` 为幂等写入（`ON CONFLICT DO NOTHING`）。`school_id` 缺失时上层直接返回空，
//! 不查库（避免无谓查询与跨校泄露）。

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;
use crate::domain::repair::{Page, PageResult};

/// 通知项（对齐前端 `NoticeItem`，列表与详情共用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeItem {
    pub id: Uuid,
    pub title: String,
    pub publisher: String,
    pub publish_time: Option<DateTime<Utc>>,
    pub valid_from: Option<NaiveDate>,
    pub valid_to: Option<NaiveDate>,
    pub status: String,
    pub is_read: bool,
    pub content: String,
    pub read_count: i64,
}

/// 发布者选项（对齐前端 `PublisherOption`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublisherOption {
    pub value: String,
    pub label: String,
}

/// 通知列表过滤条件。
#[derive(Debug, Clone, Default)]
pub struct NoticeFilter {
    pub keyword: Option<String>,
    pub publisher: Option<String>,
    pub status: Option<String>,
}

/// 通知仓储：只读列表/详情/发布者 + 幂等标记已读。
#[async_trait]
pub trait NoticeRepo: Send + Sync {
    /// 列表：按 `school_id` 隔离，`is_read` 关联 `user_id`。
    async fn list(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        filter: &NoticeFilter,
        page: Page,
    ) -> RepoResult<PageResult<NoticeItem>>;

    /// 详情：同时校验 `school_id` 归属，不匹配返回 `None`（不泄露存在性）。
    async fn find(
        &self,
        id: Uuid,
        user_id: Uuid,
        school_id: Uuid,
    ) -> RepoResult<Option<NoticeItem>>;

    /// 发布者去重列表（按学校范围）。
    async fn list_publishers(&self, school_id: Uuid) -> RepoResult<Vec<PublisherOption>>;

    /// 幂等标记已读（`ON CONFLICT DO NOTHING`）。
    async fn mark_read(&self, notice_id: Uuid, user_id: Uuid) -> RepoResult<()>;
}

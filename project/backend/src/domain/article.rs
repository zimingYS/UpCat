//! 资讯文章领域模型与仓储端口。
//!
//! 状态机：`draft`（草稿）→ `published`（已发布）→ `offline`（已下架），
//! 与 `articles.status` 的 CHECK 约束一致；发布时写入 `published_at`，下架保留历史时间。
//!
//! 分类走统一的标签体系（`tags.kind = 'article_category'`），通过 `article_tags` 关联，
//! 与职位分类（`job_tags`）保持同一套维护入口。

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 文章记录（管理端列表 / 详情共用）。
#[derive(Debug, Clone)]
pub struct ArticleRecord {
    pub id: Uuid,
    pub title: String,
    pub summary: String,
    pub content: String,
    pub cover_url: Option<String>,
    /// `draft` / `published` / `offline`
    pub status: String,
    /// 分类标签 slug（如 `guide`），未分类为 None。
    pub category: Option<String>,
    pub category_name: Option<String>,
    /// 真实作者账号（审计用）。
    pub author_id: Uuid,
    /// 署名（编辑笔名，可为空则回退账号名）。
    pub author_name: String,
    /// 阅读量（学生端打开详情时 +1）。
    pub views_count: i64,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 文章列表过滤。
#[derive(Debug, Clone, Default)]
pub struct ArticleFilter {
    /// 标题 / 摘要模糊搜索
    pub keyword: Option<String>,
    pub status: Option<String>,
    /// 分类标签 slug
    pub category: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// 新建 / 更新文章命令。
#[derive(Debug, Clone)]
pub struct ArticleInput {
    pub title: String,
    pub summary: String,
    pub content: String,
    pub cover_url: Option<String>,
    /// 分类标签 slug；空字符串表示取消分类。
    pub category: Option<String>,
}

/// 文章看板统计。
#[derive(Debug, Clone, Default)]
pub struct ArticleStats {
    pub total: i64,
    pub published: i64,
    pub draft: i64,
    pub offline: i64,
    /// 全部文章阅读量合计（看板「累计阅读」）。
    pub total_views: i64,
}

/// 文章仓储端口。
#[async_trait::async_trait]
pub trait ArticleRepo: Send + Sync {
    async fn list(&self, filter: &ArticleFilter) -> RepoResult<Vec<ArticleRecord>>;
    async fn count(&self, filter: &ArticleFilter) -> RepoResult<i64>;
    /// 详情；不存在返回 `Ok(None)`，由应用层决定 404。
    async fn find(&self, id: Uuid) -> RepoResult<Option<ArticleRecord>>;
    /// 新建（`status` 由应用层按「是否直接发布」决定）。
    async fn create(
        &self,
        author_id: Uuid,
        author_name: &str,
        input: &ArticleInput,
        status: &str,
    ) -> RepoResult<Uuid>;
    async fn update(&self, id: Uuid, input: &ArticleInput) -> RepoResult<()>;
    /// 状态流转；发布时补 `published_at`。
    async fn change_status(&self, id: Uuid, status: &str) -> RepoResult<()>;
    async fn delete(&self, id: Uuid) -> RepoResult<()>;
    async fn stats(&self) -> RepoResult<ArticleStats>;
    /// 阅读计数 +1（学生端打开详情调用）；返回累计阅读量。
    async fn increment_views(&self, id: Uuid) -> RepoResult<i64>;
    /// 覆盖式设置文章分类（tag slug），`None` 表示清空。
    async fn set_category(&self, id: Uuid, slug: Option<&str>) -> RepoResult<()>;
}

/// 文章正文的最小长度（避免空壳文章进入发布态）。
pub const MIN_CONTENT_CHARS: usize = 40;

/// 允许的文章状态。
pub const ARTICLE_STATUSES: [&str; 3] = ["draft", "published", "offline"];

/// `metrics` 等 JSONB 字段的统一取值（null → 空对象）。
pub fn json_object(value: Option<Value>) -> Value {
    match value {
        Some(Value::Object(map)) => Value::Object(map),
        _ => Value::Object(Default::default()),
    }
}

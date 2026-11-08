//! 标签领域模型与仓储端口。
//!
//! 用途：把「考研 / 保研 / 留学」这类业务标签从硬编码枚举改为可由管理员维护的字典，
//! 三端（学生 / 教师 / 管理）共用同一份标签数据。
//!
//! - `tags`：全局标签字典（`slug` 稳定用于筛选传参，`name` 可改用于展示）；
//! - `institution_tags`：院校与标签多对多（一所院校可有多个标签）。
//!
//! 本模块不涉及 HTTP 与 SQL，便于独立单测。

use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 标签（管理端列表项，含引用计数）。
#[derive(Debug, Clone)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
    /// 稳定标识（前端筛选传参，如 `kaoyan` / `baoyan` / `liuxue`）。
    pub slug: String,
    /// 标签分类：`institution_tag` / `level` / `article_category`。
    pub kind: String,
    /// 展示颜色（十六进制，如 `#409EFF`）。
    pub color: String,
    pub sort: i32,
    pub enabled: bool,
    pub remark: Option<String>,
    /// 已关联的院校数量（删除前参考）。
    pub usage: i64,
}

/// 标签芯片（挂在院校上展示，仅必要字段）。
#[derive(Debug, Clone)]
pub struct TagChip {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub color: String,
}

/// 新建 / 更新标签命令。
#[derive(Debug, Clone)]
pub struct UpsertTag {
    pub name: String,
    pub slug: String,
    pub kind: String,
    pub color: String,
    pub sort: i32,
    pub enabled: bool,
    pub remark: Option<String>,
}

/// 标签仓储端口。
#[async_trait::async_trait]
pub trait TagRepo: Send + Sync {
    /// 标签列表；`include_disabled = false` 时仅返回启用中的标签（三端筛选用）。
    /// `kind = None` 时返回所有分类，否则仅返回该分类下的标签。
    async fn list_tags(&self, include_disabled: bool, kind: Option<&str>) -> RepoResult<Vec<Tag>>;

    /// 新建标签（`slug` 唯一，冲突返回 Conflict）。
    async fn create_tag(&self, cmd: &UpsertTag) -> RepoResult<Uuid>;

    /// 更新标签（按 id）。
    async fn update_tag(&self, id: Uuid, cmd: &UpsertTag) -> RepoResult<()>;

    /// 删除标签（级联解除院校关联）。
    async fn delete_tag(&self, id: Uuid) -> RepoResult<()>;

    /// 覆盖式设置某院校的标签集合（先删后插，事务内完成）。
    async fn set_institution_tags(&self, institution_id: Uuid, tag_ids: &[Uuid]) -> RepoResult<()>;

    /// 某院校当前标签（按 sort、name 排序）。
    async fn tags_of_institution(&self, institution_id: Uuid) -> RepoResult<Vec<TagChip>>;
}

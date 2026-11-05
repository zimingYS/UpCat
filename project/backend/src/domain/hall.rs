//! 办事大厅领域：办事分类与事项实体 + 仓储端口。
//!
//! 设计定位：按学校隔离的办事大厅内容（分类 + 事项）；只读查询，无写路径。
//! 身份与学校范围由 `application` 层从认证上下文取用，端口不承载鉴权规则。

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 办事分类（对齐前端契约，仅暴露 key/label）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HallCategory {
    pub key: String,
    pub label: String,
}

/// 办事事项（`category` 为所属分类的 `key`，对齐前端契约）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HallItem {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub category: String,
    pub icon: String,
    pub handler_count: i32,
}

/// 办事大厅仓储端口（只读，按学校隔离）。
#[async_trait]
pub trait HallRepo: Send + Sync {
    /// 按学校取办事分类（按 `sort_order` 升序）。
    async fn list_categories(&self, school_id: Uuid) -> RepoResult<Vec<HallCategory>>;
    /// 按学校取启用的办事事项；`category` 匹配 `hall_categories.key`，`keyword` 对 `title` 模糊匹配。
    async fn list_items(
        &self,
        school_id: Uuid,
        category: Option<&str>,
        keyword: Option<&str>,
    ) -> RepoResult<Vec<HallItem>>;
}
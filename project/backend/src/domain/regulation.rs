//! 制度文件领域模型与仓储端口。
//!
//! 复用知识库已有的 `documents` / `document_chunks` 表，不新建表：
//! - 制度文档 = documents 行（publish_status 映射为前端 status）；
//! - 条款 = document_chunks 行（article_no→clause_no，heading_path→title）；
//! - 分类来自全局字典 dict_items（category_code = 'regulation_category'），
//!   本期 documents 与 dict_items 无直接关联，列表统一返回 "other"。
//!
//! 状态映射：published→effective，archived→repealed，pending_review→draft。

use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 制度文档（领域实体，不包含 HTTP 细节）。
#[derive(Debug, Clone)]
pub struct RegulationDoc {
    pub id: Uuid,
    pub title: String,
    pub publisher: String,
    pub doc_no: Option<String>,
    pub version: Option<String>,
    pub effective_date: Option<NaiveDate>,
    /// "effective" | "repealed" | "draft"
    pub status: String,
    /// 本期统一 "other"（documents 与 dict_items 暂无关联）。
    pub category: String,
    /// 列表为首段预览；详情为全部片段拼接。
    pub content: String,
    /// 列表恒为空（性能）；详情按 chunk_index 升序填充。
    pub clauses: Vec<RegulationClause>,
}

/// 制度条款（对应 document_chunks 一行）。
#[derive(Debug, Clone)]
pub struct RegulationClause {
    pub id: Uuid,
    pub clause_no: Option<String>,
    pub title: Option<String>,
    pub content: String,
}

/// 分类选项（来自 dict_items）。
#[derive(Debug, Clone)]
pub struct CategoryOption {
    pub value: String,
    pub label: String,
}

/// 列表过滤参数（分页归一化在 API 层完成）。
#[derive(Debug, Clone)]
pub struct RegulationFilter {
    pub keyword: Option<String>,
    /// 本期不生效（documents 与 dict_items 无关联），保留以稳定前端契约。
    pub category: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

impl RegulationFilter {
    /// OFFSET（page 从 1 起计）。
    pub fn offset(&self) -> i64 {
        i64::from(self.page.saturating_sub(1)) * i64::from(self.page_size)
    }
}

/// 制度文档仓储端口（由 infrastructure 实现）。
#[async_trait]
pub trait RegulationRepo: Send + Sync {
    /// 分页列表（clauses 恒为空）；返回 (items, total)。
    async fn list(
        &self,
        school_id: Uuid,
        filter: &RegulationFilter,
    ) -> RepoResult<(Vec<RegulationDoc>, i64)>;
    /// 详情（含全部条款与拼接正文）；不存在返回 None。
    async fn get_by_id(&self, id: Uuid, school_id: Uuid) -> RepoResult<Option<RegulationDoc>>;
    /// 制度分类选项（dict_items.category_code = 'regulation_category'）。
    async fn categories(&self) -> RepoResult<Vec<CategoryOption>>;
}

/// 将 documents.publish_status 映射为前端 status。
pub fn map_publish_status(publish_status: &str) -> &'static str {
    match publish_status {
        "published" => "effective",
        "archived" => "repealed",
        _ => "draft",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_mapping() {
        assert_eq!(map_publish_status("published"), "effective");
        assert_eq!(map_publish_status("archived"), "repealed");
        assert_eq!(map_publish_status("pending_review"), "draft");
        assert_eq!(map_publish_status("unknown"), "draft");
    }

    #[test]
    fn offset_is_zero_based() {
        let f = RegulationFilter {
            keyword: None,
            category: None,
            page: 1,
            page_size: 20,
        };
        assert_eq!(f.offset(), 0);
        let f2 = RegulationFilter {
            keyword: None,
            category: None,
            page: 3,
            page_size: 20,
        };
        assert_eq!(f2.offset(), 40);
    }
}
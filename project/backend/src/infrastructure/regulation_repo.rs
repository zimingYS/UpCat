//! 制度文件仓储 sqlx 实现（复用 documents / document_chunks / dict_items）。
//!
//! 与同层仓储同构：`db=None` 或连接层失败统一 `RepoError::Unavailable`；
//! SQL 全部参数绑定，不拼接用户输入。

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::regulation::{
    CategoryOption, RegulationClause, RegulationDoc, RegulationFilter, RegulationRepo,
    map_publish_status,
};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

/// 列表行（含首段预览正文）。
#[derive(sqlx::FromRow)]
struct RegulationListRow {
    id: Uuid,
    title: String,
    issuing_authority: String,
    document_no: Option<String>,
    version_label: Option<String>,
    effective_from: Option<NaiveDate>,
    publish_status: String,
    preview_content: String,
}

/// 详情行（不含正文，正文单独聚合查询）。
#[derive(sqlx::FromRow)]
struct RegulationDetailRow {
    id: Uuid,
    title: String,
    issuing_authority: String,
    document_no: Option<String>,
    version_label: Option<String>,
    effective_from: Option<NaiveDate>,
    publish_status: String,
}

/// 条款行。
#[derive(sqlx::FromRow)]
struct ClauseRow {
    id: Uuid,
    article_no: Option<String>,
    heading_path: Option<String>,
    content: String,
}

#[derive(Clone)]
pub struct SqlxRegulationRepo {
    pool: Option<PgPool>,
}

impl SqlxRegulationRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RegulationRepo for SqlxRegulationRepo {
    async fn list(
        &self,
        school_id: Uuid,
        filter: &RegulationFilter,
    ) -> RepoResult<(Vec<RegulationDoc>, i64)> {
        let pool = pool_or_unavailable(&self.pool)?;
        let keyword = filter.keyword.as_deref();

        let rows = sqlx::query_as::<_, RegulationListRow>(
            "SELECT d.id, d.title, d.issuing_authority, d.document_no, d.version_label, \
                    d.effective_from, d.publish_status, \
                    COALESCE((SELECT dc.content FROM document_chunks dc \
                              WHERE dc.document_id = d.id AND dc.superseded_at IS NULL \
                              ORDER BY dc.chunk_index LIMIT 1), '') AS preview_content \
             FROM documents d \
             WHERE d.school_id = $1 \
               AND d.publish_status IN ('published', 'archived', 'pending_review') \
               AND ($2::text IS NULL OR d.title ILIKE ('%' || $2 || '%')) \
             ORDER BY d.created_at DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(school_id)
        .bind(keyword)
        .bind(i64::from(filter.page_size))
        .bind(filter.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM documents d \
             WHERE d.school_id = $1 \
               AND d.publish_status IN ('published', 'archived', 'pending_review') \
               AND ($2::text IS NULL OR d.title ILIKE ('%' || $2 || '%'))",
        )
        .bind(school_id)
        .bind(keyword)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let items = rows
            .into_iter()
            .map(|r| RegulationDoc {
                id: r.id,
                title: r.title,
                publisher: r.issuing_authority,
                doc_no: r.document_no,
                version: r.version_label,
                effective_date: r.effective_from,
                status: map_publish_status(&r.publish_status).to_string(),
                category: "other".to_string(),
                content: r.preview_content,
                clauses: Vec::new(),
            })
            .collect();

        Ok((items, total))
    }

    async fn get_by_id(&self, id: Uuid, school_id: Uuid) -> RepoResult<Option<RegulationDoc>> {
        let pool = pool_or_unavailable(&self.pool)?;

        let row = sqlx::query_as::<_, RegulationDetailRow>(
            "SELECT d.id, d.title, d.issuing_authority, d.document_no, d.version_label, \
                    d.effective_from, d.publish_status \
             FROM documents d \
             WHERE d.id = $1 AND d.school_id = $2",
        )
        .bind(id)
        .bind(school_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

        let Some(row) = row else {
            return Ok(None);
        };

        // 条款：按 chunk_index 升序。
        let clause_rows = sqlx::query_as::<_, ClauseRow>(
            "SELECT id, article_no, heading_path, content \
             FROM document_chunks \
             WHERE document_id = $1 AND superseded_at IS NULL \
             ORDER BY chunk_index",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        // 全文：所有有效片段按 chunk_index 拼接；无片段则 NULL → 空串。
        let full_content: Option<String> = sqlx::query_scalar::<_, Option<String>>(
            "SELECT string_agg(content, E'\n\n' ORDER BY chunk_index) \
             FROM document_chunks \
             WHERE document_id = $1 AND superseded_at IS NULL",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let clauses: Vec<RegulationClause> = clause_rows
            .into_iter()
            .map(|c| RegulationClause {
                id: c.id,
                clause_no: c.article_no,
                title: c.heading_path,
                content: c.content,
            })
            .collect();

        Ok(Some(RegulationDoc {
            id: row.id,
            title: row.title,
            publisher: row.issuing_authority,
            doc_no: row.document_no,
            version: row.version_label,
            effective_date: row.effective_from,
            status: map_publish_status(&row.publish_status).to_string(),
            category: "other".to_string(),
            content: full_content.unwrap_or_default(),
            clauses,
        }))
    }

    async fn categories(&self) -> RepoResult<Vec<CategoryOption>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (String, String)>(
            "SELECT value, label FROM dict_items \
             WHERE category_code = 'regulation_category' AND is_enabled = true \
             ORDER BY sort_order",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(|(value, label)| CategoryOption { value, label })
            .collect())
    }
}
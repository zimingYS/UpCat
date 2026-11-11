//! 提示词库仓储实现（sqlx）。
//!
//! 数据表：`prompt_templates`（管理端可编辑的 system prompt 片段）。

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::prompt::{NewPrompt, PromptPatch, PromptRepo, PromptTemplate};

/// 提示词仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxPromptRepo {
    pool: Option<PgPool>,
}

impl SqlxPromptRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        sqlx::Error::RowNotFound => RepoError::NotFound,
        _ => RepoError::Database(err.to_string()),
    }
}

#[derive(sqlx::FromRow)]
struct PromptRow {
    id: Uuid,
    slug: String,
    title: String,
    category: String,
    content: String,
    enabled: bool,
    sort_order: i32,
    updated_by: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PromptRow> for PromptTemplate {
    fn from(row: PromptRow) -> Self {
        PromptTemplate {
            id: row.id,
            slug: row.slug,
            title: row.title,
            category: row.category,
            content: row.content,
            enabled: row.enabled,
            sort_order: row.sort_order,
            updated_by: row.updated_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const LIST_SQL: &str =
    "SELECT id, slug, title, category, content, enabled, sort_order, updated_by, created_at, \
     updated_at FROM prompt_templates ORDER BY sort_order, created_at";

const LIST_ENABLED_SQL: &str =
    "SELECT id, slug, title, category, content, enabled, sort_order, updated_by, created_at, \
     updated_at FROM prompt_templates WHERE enabled ORDER BY sort_order, created_at";

const FIND_SQL: &str =
    "SELECT id, slug, title, category, content, enabled, sort_order, updated_by, created_at, \
     updated_at FROM prompt_templates WHERE id = $1";

#[async_trait::async_trait]
impl PromptRepo for SqlxPromptRepo {
    async fn list(&self) -> RepoResult<Vec<PromptTemplate>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, PromptRow>(LIST_SQL)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(PromptTemplate::from).collect())
    }

    async fn list_enabled(&self) -> RepoResult<Vec<PromptTemplate>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, PromptRow>(LIST_ENABLED_SQL)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(PromptTemplate::from).collect())
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<PromptTemplate>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, PromptRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(PromptTemplate::from))
    }

    async fn create(&self, cmd: &NewPrompt) -> RepoResult<PromptTemplate> {
        let pool = pool_or_unavailable(&self.pool)?;
        // slug 冲突时抛 Conflict，应用层翻成「标识已存在」这种可读提示。
        // 刻意用字面量而非 format!：sqlx 0.9 只接受 &'static str，动态拼接需人工审计
        const SQL: &str = "WITH inserted AS ( \
                 INSERT INTO prompt_templates \
                     (slug, title, category, content, enabled, sort_order, updated_by) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7) \
                 RETURNING id, slug, title, category, content, enabled, sort_order, \
                           updated_by, created_at, updated_at \
             ) \
             SELECT id, slug, title, category, content, enabled, sort_order, \
                    updated_by, created_at, updated_at FROM inserted";
        let row = sqlx::query_as::<_, PromptRow>(SQL)
            .bind(&cmd.slug)
            .bind(&cmd.title)
            .bind(&cmd.category)
            .bind(&cmd.content)
            .bind(cmd.enabled)
            .bind(cmd.sort_order)
            .bind(&cmd.updated_by)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(PromptTemplate::from(row))
    }

    async fn update(&self, id: Uuid, patch: &PromptPatch) -> RepoResult<PromptTemplate> {
        let pool = pool_or_unavailable(&self.pool)?;
        // COALESCE：未传的字段保持原值，PATCH 语义与前端「只发改动项」一致
        const SQL: &str = "WITH updated AS ( \
                 UPDATE prompt_templates SET \
                     title = COALESCE($2, title), \
                     category = COALESCE($3, category), \
                     content = COALESCE($4, content), \
                     enabled = COALESCE($5, enabled), \
                     sort_order = COALESCE($6, sort_order), \
                     updated_by = COALESCE($7, updated_by), \
                     updated_at = now() \
                 WHERE id = $1 \
                 RETURNING id, slug, title, category, content, enabled, sort_order, \
                           updated_by, created_at, updated_at \
             ) \
             SELECT id, slug, title, category, content, enabled, sort_order, \
                    updated_by, created_at, updated_at FROM updated";
        let row = sqlx::query_as::<_, PromptRow>(SQL)
            .bind(id)
            .bind(&patch.title)
            .bind(&patch.category)
            .bind(&patch.content)
            .bind(patch.enabled)
            .bind(patch.sort_order)
            .bind(&patch.updated_by)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?
            .ok_or(RepoError::NotFound)?;
        Ok(PromptTemplate::from(row))
    }

    async fn delete(&self, id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let affected = sqlx::query("DELETE FROM prompt_templates WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(affected.rows_affected() > 0)
    }
}

//! AI 分析报告仓储实现（sqlx）。
//!
//! 数据表：`reports`（报告正文与指标快照）、`tasks`（生成任务，可选关联）。

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::report::{ReportDraft, ReportFilter, ReportRecord, ReportRepo, ReportStats};

/// 报告仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxReportRepo {
    pool: Option<PgPool>,
}

impl SqlxReportRepo {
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
        _ => RepoError::Database(err.to_string()),
    }
}

#[derive(sqlx::FromRow)]
struct ReportRow {
    id: Uuid,
    title: String,
    kind: String,
    scope: String,
    scope_value: Option<String>,
    status: String,
    engine: String,
    summary: String,
    content: String,
    metrics: Value,
    error: Option<String>,
    created_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
}

impl From<ReportRow> for ReportRecord {
    fn from(row: ReportRow) -> Self {
        ReportRecord {
            id: row.id,
            title: row.title,
            kind: row.kind,
            scope: row.scope,
            scope_value: row.scope_value,
            status: row.status,
            engine: row.engine,
            summary: row.summary,
            content: row.content,
            metrics: row.metrics,
            error: row.error,
            created_at: row.created_at,
            finished_at: row.finished_at,
        }
    }
}

/// 列表 SQL（静态字符串，sqlx 不接受运行时拼接）。
const LIST_SQL: &str = "SELECT id, title, kind, scope, scope_value, status, engine, \
        summary, content, metrics, error, created_at, finished_at FROM reports \
 WHERE ($1::text IS NULL OR title ILIKE '%' || $1 || '%' OR summary ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR status = $2) \
   AND ($3::text IS NULL OR kind = $3) \
 ORDER BY created_at DESC LIMIT $4 OFFSET $5";

/// 计数 SQL（与 `LIST_SQL` 的 WHERE 一致）。
const COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM reports \
 WHERE ($1::text IS NULL OR title ILIKE '%' || $1 || '%' OR summary ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR status = $2) \
   AND ($3::text IS NULL OR kind = $3)";

/// 详情 SQL。
const FIND_SQL: &str = "SELECT id, title, kind, scope, scope_value, status, engine, \
        summary, content, metrics, error, created_at, finished_at FROM reports WHERE id = $1";

#[async_trait::async_trait]
impl ReportRepo for SqlxReportRepo {
    async fn list(&self, filter: &ReportFilter) -> RepoResult<Vec<ReportRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ReportRow>(LIST_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(filter.kind.as_deref())
            .bind(i64::from(filter.page_size))
            .bind(i64::from(filter.page.saturating_sub(1)) * i64::from(filter.page_size))
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ReportRecord::from).collect())
    }

    async fn count(&self, filter: &ReportFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let total = sqlx::query_scalar::<_, i64>(COUNT_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(filter.kind.as_deref())
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(total)
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<ReportRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ReportRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(ReportRecord::from))
    }

    async fn create(
        &self,
        draft: &ReportDraft,
        generated_by: Uuid,
        task_id: Option<Uuid>,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id = sqlx::query_scalar(
            "INSERT INTO reports (title, kind, scope, scope_value, status, task_id, generated_by) \
             VALUES ($1, $2, $3, $4, 'running', $5, $6) RETURNING id",
        )
        .bind(&draft.title)
        .bind(&draft.kind)
        .bind(&draft.scope)
        .bind(draft.scope_value.as_deref())
        .bind(task_id)
        .bind(generated_by)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(id)
    }

    async fn finish(
        &self,
        id: Uuid,
        engine: &str,
        summary: &str,
        content: &str,
        metrics: &Value,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE reports SET status = 'done', engine = $2, summary = $3, content = $4, \
                    metrics = $5, error = NULL, finished_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(engine)
        .bind(summary)
        .bind(content)
        .bind(metrics)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn fail(&self, id: Uuid, error: &str) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE reports SET status = 'failed', error = $2, finished_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(error)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM reports WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn stats(&self) -> RepoResult<ReportStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64)>(
            "SELECT COUNT(*)::bigint, \
                    COUNT(*) FILTER (WHERE status = 'done')::bigint, \
                    COUNT(*) FILTER (WHERE status IN ('pending', 'running'))::bigint, \
                    COUNT(*) FILTER (WHERE status = 'failed')::bigint \
             FROM reports",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(ReportStats {
            total: row.0,
            done: row.1,
            running: row.2,
            failed: row.3,
        })
    }
}

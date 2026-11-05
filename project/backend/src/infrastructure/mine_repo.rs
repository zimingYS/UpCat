//! 我的申请仓储实现（SQLx 运行时 API）。
//!
//! 与 `repair_repo.rs` 同构：`db=None` 或连接层失败统一返回 `RepoError::Unavailable`；
//! SQL 全部参数绑定。列名 `type` 为 SQL 关键字，行结构以 `type_` 接收并在 SQL 中 alias。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::mine::{ApplicationDetail, ApplicationItem, ApplicationRepo, ProcessNode};
use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::repair::{Page, PageResult};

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

/// 列表行（`type` alias 为 `type_` 避开关键字）。
#[derive(sqlx::FromRow)]
struct ApplicationItemRow {
    id: Uuid,
    type_: String,
    title: String,
    status: String,
    submitted_at: DateTime<Utc>,
}

/// 详情行。
#[derive(sqlx::FromRow)]
struct ApplicationDetailRow {
    id: Uuid,
    type_: String,
    title: String,
    status: String,
    submitted_at: DateTime<Utc>,
    content: String,
}

/// 事件行（JOIN users 取 operator 名）。
#[derive(sqlx::FromRow)]
struct ProcessNodeRow {
    id: Uuid,
    action: String,
    operator: String,
    time: DateTime<Utc>,
    remark: String,
}

#[derive(Clone)]
pub struct SqlxApplicationRepo {
    pool: Option<PgPool>,
}

impl SqlxApplicationRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ApplicationRepo for SqlxApplicationRepo {
    async fn list_by_applicant(
        &self,
        applicant_id: Uuid,
        status_filter: Option<String>,
        page: Page,
    ) -> RepoResult<PageResult<ApplicationItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ApplicationItemRow>(
            "SELECT id, type as type_, title, status, created_at as submitted_at \
             FROM applications \
             WHERE applicant_id = $1 AND ($2::text IS NULL OR $2 = 'all' OR status = $2) \
             ORDER BY created_at DESC LIMIT $3 OFFSET $4",
        )
        .bind(applicant_id)
        .bind(status_filter.as_deref())
        .bind(i64::from(page.page_size))
        .bind(page.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM applications \
             WHERE applicant_id = $1 AND ($2::text IS NULL OR $2 = 'all' OR status = $2)",
        )
        .bind(applicant_id)
        .bind(status_filter.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        Ok(PageResult {
            items: rows
                .into_iter()
                .map(|r| ApplicationItem {
                    id: r.id,
                    r#type: r.type_,
                    title: r.title,
                    status: r.status,
                    submitted_at: r.submitted_at,
                })
                .collect(),
            total,
        })
    }

    async fn find_detail(
        &self,
        id: Uuid,
        applicant_id: Uuid,
    ) -> RepoResult<Option<ApplicationDetail>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ApplicationDetailRow>(
            "SELECT id, type as type_, title, status, created_at as submitted_at, content \
             FROM applications WHERE id = $1 AND applicant_id = $2",
        )
        .bind(id)
        .bind(applicant_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

        Ok(row.map(|r| ApplicationDetail {
            id: r.id,
            r#type: r.type_,
            title: r.title,
            status: r.status,
            submitted_at: r.submitted_at,
            content: r.content,
        }))
    }

    async fn list_events(&self, application_id: Uuid) -> RepoResult<Vec<ProcessNode>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ProcessNodeRow>(
            "SELECT ae.id, ae.action, u.username as operator, ae.created_at as time, ae.remark \
             FROM application_events ae \
             JOIN users u ON u.id = ae.operator_id \
             WHERE ae.application_id = $1 ORDER BY ae.created_at",
        )
        .bind(application_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(|r| ProcessNode {
                id: r.id,
                action: r.action,
                operator: r.operator,
                time: r.time,
                remark: r.remark,
            })
            .collect())
    }
}
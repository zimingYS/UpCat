//! 通知公告仓储实现（SQLx 运行时 API）。
//!
//! 与 `repair_repo.rs` 同构：`db=None` 或连接层失败统一返回 `RepoError::Unavailable`；
//! SQL 全部参数绑定。`is_read` 由 LEFT JOIN + COALESCE 推导。

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::notice::{NoticeFilter, NoticeItem, NoticeRepo, PublisherOption};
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

/// 通知行（`is_read` 由 LEFT JOIN 推导）。
#[derive(sqlx::FromRow)]
struct NoticeRow {
    id: Uuid,
    title: String,
    publisher: String,
    publish_time: Option<DateTime<Utc>>,
    valid_from: Option<NaiveDate>,
    valid_to: Option<NaiveDate>,
    status: String,
    is_read: bool,
    content: String,
    read_count: i64,
}

#[derive(sqlx::FromRow)]
struct PublisherRow {
    value: String,
    label: String,
}

#[derive(Clone)]
pub struct SqlxNoticeRepo {
    pool: Option<PgPool>,
}

impl SqlxNoticeRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl NoticeRepo for SqlxNoticeRepo {
    async fn list(
        &self,
        user_id: Uuid,
        school_id: Uuid,
        filter: &NoticeFilter,
        page: Page,
    ) -> RepoResult<PageResult<NoticeItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, NoticeRow>(
            "SELECT n.id, n.title, n.publisher, n.published_at as publish_time, \
                    n.valid_from, n.valid_to, n.status, \
                    COALESCE(nr.read_at IS NOT NULL, false) as is_read, n.content, \
                    (SELECT COUNT(*) FROM notice_reads WHERE notice_id = n.id) as read_count \
             FROM notices n \
             LEFT JOIN notice_reads nr ON nr.notice_id = n.id AND nr.user_id = $1 \
             WHERE n.school_id = $2 \
               AND ($3::text IS NULL OR n.title ILIKE '%' || $3 || '%') \
               AND ($4::text IS NULL OR n.publisher = $4) \
               AND ($5::text IS NULL OR n.status = $5) \
             ORDER BY n.created_at DESC LIMIT $6 OFFSET $7",
        )
        .bind(user_id)
        .bind(school_id)
        .bind(filter.keyword.as_deref())
        .bind(filter.publisher.as_deref())
        .bind(filter.status.as_deref())
        .bind(i64::from(page.page_size))
        .bind(page.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM notices n \
             WHERE n.school_id = $1 \
               AND ($2::text IS NULL OR n.title ILIKE '%' || $2 || '%') \
               AND ($3::text IS NULL OR n.publisher = $3) \
               AND ($4::text IS NULL OR n.status = $4)",
        )
        .bind(school_id)
        .bind(filter.keyword.as_deref())
        .bind(filter.publisher.as_deref())
        .bind(filter.status.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        Ok(PageResult {
            items: rows.into_iter().map(row_to_item).collect(),
            total,
        })
    }

    async fn find(
        &self,
        id: Uuid,
        user_id: Uuid,
        school_id: Uuid,
    ) -> RepoResult<Option<NoticeItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, NoticeRow>(
            "SELECT n.id, n.title, n.publisher, n.published_at as publish_time, \
                    n.valid_from, n.valid_to, n.status, \
                    COALESCE(nr.read_at IS NOT NULL, false) as is_read, n.content, \
                    (SELECT COUNT(*) FROM notice_reads WHERE notice_id = n.id) as read_count \
             FROM notices n \
             LEFT JOIN notice_reads nr ON nr.notice_id = n.id AND nr.user_id = $1 \
             WHERE n.id = $2 AND n.school_id = $3",
        )
        .bind(user_id)
        .bind(id)
        .bind(school_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(row_to_item))
    }

    async fn list_publishers(&self, school_id: Uuid) -> RepoResult<Vec<PublisherOption>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, PublisherRow>(
            "SELECT DISTINCT publisher as value, publisher as label \
             FROM notices WHERE school_id = $1 ORDER BY publisher",
        )
        .bind(school_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|r| PublisherOption {
                value: r.value,
                label: r.label,
            })
            .collect())
    }

    async fn mark_read(&self, notice_id: Uuid, user_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "INSERT INTO notice_reads (notice_id, user_id) VALUES ($1, $2) \
             ON CONFLICT (notice_id, user_id) DO NOTHING",
        )
        .bind(notice_id)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }
}

fn row_to_item(r: NoticeRow) -> NoticeItem {
    NoticeItem {
        id: r.id,
        title: r.title,
        publisher: r.publisher,
        publish_time: r.publish_time,
        valid_from: r.valid_from,
        valid_to: r.valid_to,
        status: r.status,
        is_read: r.is_read,
        content: r.content,
        read_count: r.read_count,
    }
}
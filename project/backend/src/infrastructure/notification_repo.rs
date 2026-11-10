//! 通知仓储实现（SQLx 运行时 API）。
//!
//! 与 `repair_repo.rs` 同构：`db=None` 或连接层失败统一返回
//! `RepoError::Unavailable`（上层映射 503）；SQL 全部参数绑定。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::notification::{
    BroadcastSpec, NotificationDraft, NotificationFilter, NotificationItem, NotificationListResult,
    NotificationRepo,
};
use crate::domain::ports::{RepoError, RepoResult};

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

/// 通知行映射（基础设施内部结构，**绝不**直接作为 API 响应）。
#[derive(sqlx::FromRow)]
struct NotificationRow {
    id: Uuid,
    user_id: Uuid,
    #[sqlx(rename = "type")]
    r#type: String,
    title: String,
    content: String,
    is_read: bool,
    link: Option<String>,
    created_at: DateTime<Utc>,
}

impl NotificationRow {
    fn into_item(self) -> NotificationItem {
        NotificationItem {
            id: self.id,
            user_id: self.user_id,
            r#type: self.r#type,
            title: self.title,
            content: self.content,
            is_read: self.is_read,
            link: self.link,
            created_at: self.created_at,
        }
    }
}

#[derive(Clone)]
pub struct SqlxNotificationRepo {
    pool: Option<PgPool>,
}

impl SqlxNotificationRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl NotificationRepo for SqlxNotificationRepo {
    async fn list_by_user(
        &self,
        user_id: Uuid,
        filter: &NotificationFilter,
    ) -> RepoResult<NotificationListResult> {
        let pool = pool_or_unavailable(&self.pool)?;
        let limit = i64::from(filter.page_size);
        let offset = i64::from(filter.page.saturating_sub(1)) * limit;

        // 列表查询：按 user_id 隔离 + 可选 type/is_read 过滤 + 分页。
        let rows = sqlx::query_as::<_, NotificationRow>(
            "SELECT id, user_id, type, title, content, is_read, link, created_at \
             FROM notifications \
             WHERE user_id = $1 \
               AND ($2::text IS NULL OR type = $2) \
               AND ($3::bool IS NULL OR is_read = $3) \
             ORDER BY created_at DESC LIMIT $4 OFFSET $5",
        )
        .bind(user_id)
        .bind(filter.r#type.as_deref())
        .bind(filter.is_read)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        // 总数：受同一 type/is_read 过滤影响（与列表一致）。
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM notifications \
             WHERE user_id = $1 \
               AND ($2::text IS NULL OR type = $2) \
               AND ($3::bool IS NULL OR is_read = $3)",
        )
        .bind(user_id)
        .bind(filter.r#type.as_deref())
        .bind(filter.is_read)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        // 未读数：该用户全部未读数，不受 type/is_read 过滤影响（前端徽标用）。
        let unread_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND is_read = false",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        Ok(NotificationListResult {
            list: rows.into_iter().map(NotificationRow::into_item).collect(),
            total,
            unread_count,
        })
    }

    async fn mark_read(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let updated = sqlx::query(
            "UPDATE notifications SET is_read = true \
             WHERE id = $1 AND user_id = $2 AND is_read = false",
        )
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(updated.rows_affected() > 0)
    }

    async fn broadcast(&self, spec: &BroadcastSpec) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 只发给启用账号：被禁用账号登录时已被拦截，写进通知流没有意义。
        let inserted = sqlx::query(
            "INSERT INTO notifications (user_id, type, title, content, link)
             SELECT id, 'system', $1, $2, $3 FROM users WHERE status = 'active'",
        )
        .bind(&spec.title)
        .bind(&spec.content)
        .bind(spec.link.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(inserted.rows_affected() as i64)
    }

    async fn create(&self, draft: &NotificationDraft) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let user_id = draft.user_id.ok_or(RepoError::Conflict)?;
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO notifications (user_id, type, title, content, link)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(user_id)
        .bind(&draft.kind)
        .bind(&draft.title)
        .bind(&draft.content)
        .bind(draft.link.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(id)
    }

    async fn create_for_role(
        &self,
        role: &str,
        draft: &NotificationDraft,
    ) -> RepoResult<Vec<(Uuid, Uuid)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 一条 SQL 完成「按角色选人 + 批量写入 + 回传收件人」，避免 N 次往返。
        let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
            "WITH ins AS (
                 INSERT INTO notifications (user_id, type, title, content, link)
                 SELECT id, $2, $3, $4, $5 FROM users
                  WHERE role = $1 AND status = 'active'
                 RETURNING id, user_id
             )
             SELECT user_id, id FROM ins",
        )
        .bind(role)
        .bind(&draft.kind)
        .bind(&draft.title)
        .bind(&draft.content)
        .bind(draft.link.as_deref())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows)
    }

    async fn unread_count(&self, user_id: Uuid) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND is_read = false",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)
    }
}

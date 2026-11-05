//! 个人历史只读仓储（SQLx 运行时 API）。
//!
//! 约束：字面量 SQL + 参数绑定；纯只读、无事务、无写路径；
//! `db=None` 或连接层失败统一返回 `RepoError::Unavailable`（上层映射 503）。
//! 行结构仅在本文件内部使用，**绝不出 infrastructure 边界**。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::profile::{ChatSession, FeedbackItem, ProfileRepo};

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

#[derive(Clone)]
pub struct SqlxProfileRepo {
    pool: Option<PgPool>,
}

impl SqlxProfileRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct ChatRow {
    id: Uuid,
    title: String,
    message_count: i32,
    last_time: DateTime<Utc>,
}

impl From<ChatRow> for ChatSession {
    fn from(r: ChatRow) -> Self {
        Self {
            id: r.id,
            title: r.title,
            message_count: r.message_count,
            last_time: r.last_time,
        }
    }
}

// `created_at` 列名与实体字段 `time` 不同，故用中间行结构 + From 映射。
#[derive(sqlx::FromRow)]
struct FeedbackRow {
    id: Uuid,
    question: String,
    rating: String,
    remark: String,
    created_at: DateTime<Utc>,
}

impl From<FeedbackRow> for FeedbackItem {
    fn from(r: FeedbackRow) -> Self {
        Self {
            id: r.id,
            question: r.question,
            rating: r.rating,
            remark: r.remark,
            time: r.created_at,
        }
    }
}

#[async_trait]
impl ProfileRepo for SqlxProfileRepo {
    async fn list_chats(&self, user_id: Uuid) -> RepoResult<Vec<ChatSession>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ChatRow>(
            "SELECT id, title, message_count, last_time \
             FROM chat_sessions WHERE user_id = $1 \
             ORDER BY last_time DESC LIMIT 50",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn list_feedbacks(&self, user_id: Uuid) -> RepoResult<Vec<FeedbackItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, FeedbackRow>(
            "SELECT id, question, rating, remark, created_at \
             FROM feedbacks WHERE user_id = $1 \
             ORDER BY created_at DESC LIMIT 50",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }
}
//! 待办仓储实现（SQLx **运行时** API，不使用编译期 `query!` 宏）。
//!
//! 与 `repair_repo.rs` / `dashboard_repo.rs` 同构：`db=None` 或连接层失败统一返回
//! `RepoError::Unavailable`（上层映射 503）；SQL 全部参数绑定，列名以字面量书写。
//! 行结构仅在本文件内部使用，**绝不出 infrastructure 边界**。

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::todo::{NewTodo, TodoItem, TodoRepo, TodoStats};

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

/// 待办行映射（基础设施内部结构，**绝不**直接作为 API 响应）。
#[derive(sqlx::FromRow)]
struct TodoRow {
    id: Uuid,
    user_id: Uuid,
    title: String,
    source: String,
    deadline: NaiveDate,
    status: String,
}

impl TodoRow {
    fn into_todo(self) -> TodoItem {
        TodoItem {
            id: self.id,
            user_id: self.user_id,
            title: self.title,
            source: self.source,
            deadline: self.deadline,
            status: self.status,
        }
    }
}

#[derive(Clone)]
pub struct SqlxTodoRepo {
    pool: Option<PgPool>,
}

impl SqlxTodoRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TodoRepo for SqlxTodoRepo {
    async fn list_by_user(&self, user_id: Uuid) -> RepoResult<Vec<TodoItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, TodoRow>(
            "SELECT id, user_id, title, source, deadline, status FROM todos \
             WHERE user_id = $1 ORDER BY deadline ASC",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(TodoRow::into_todo).collect())
    }

    async fn stats_by_user(&self, user_id: Uuid) -> RepoResult<TodoStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let (today, week, done) = sqlx::query_as::<_, (i64, i64, i64)>(
            "SELECT \
                COUNT(*) FILTER (WHERE deadline = CURRENT_DATE AND status = 'pending') as today, \
                COUNT(*) FILTER (WHERE deadline <= CURRENT_DATE + INTERVAL '7 days' AND status = 'pending') as week, \
                COUNT(*) FILTER (WHERE status = 'done') as done \
             FROM todos WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(TodoStats { today, week, done })
    }

    async fn create(&self, cmd: &NewTodo) -> RepoResult<TodoItem> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, TodoRow>(
            "INSERT INTO todos (user_id, title, source, deadline) \
             VALUES ($1, $2, 'manual', $3) \
             RETURNING id, user_id, title, source, deadline, status",
        )
        .bind(cmd.user_id)
        .bind(&cmd.title)
        .bind(cmd.deadline)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.into_todo())
    }

    async fn complete(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE todos SET status = 'done', updated_at = now() \
             WHERE id = $1 AND user_id = $2 AND status = 'pending'",
        )
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn delete(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM todos WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }
}
//! 首页聚合只读仓储（SQLx **运行时** API）。
//!
//! 约束：字面量 SQL + 参数绑定（禁用 `sqlx::query!`/`query_as!` 宏，禁止 `format!` 拼 SQL）；
//! **纯只读、无事务、无写路径**；`db=None` 或连接层失败统一返回 `RepoError::Unavailable`（上层映射 503）。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::dashboard::{AdminRecentDoc, AdminStats};
use crate::domain::ports::{AdminDashboardRepo, RepoError, RepoResult, SchoolRepo};
use crate::infrastructure::db_error::map_db_error;

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

#[derive(Clone)]
pub struct SqlxSchoolRepo {
    pool: Option<PgPool>,
}

impl SqlxSchoolRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SchoolRepo for SqlxSchoolRepo {
    async fn find_name(&self, school_id: Uuid) -> RepoResult<Option<String>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (String,)>("SELECT name FROM schools WHERE id = $1")
            .bind(school_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(|(name,)| name))
    }

    async fn list_all(&self) -> RepoResult<Vec<(Uuid, String)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows =
            sqlx::query_as::<_, (Uuid, String)>("SELECT id, name FROM schools ORDER BY created_at")
                .fetch_all(pool)
                .await
                .map_err(map_db_error)?;
        Ok(rows)
    }
}

/// 管理员工作台只读仓储（统计聚合 + 最近文档）。
#[derive(Clone)]
pub struct SqlxAdminDashboardRepo {
    pool: Option<PgPool>,
}

impl SqlxAdminDashboardRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AdminDashboardRepo for SqlxAdminDashboardRepo {
    async fn load_stats(&self) -> RepoResult<AdminStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row: (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT \
                (SELECT count(*) FROM documents), \
                (SELECT count(*) FROM document_chunks WHERE superseded_at IS NULL), \
                (SELECT count(*) FROM documents WHERE publish_status = 'pending_review'), \
                (SELECT COALESCE(sum(message_count), 0)::bigint FROM chat_sessions)",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(AdminStats {
            doc_total: row.0,
            chunk_count: row.1,
            pending_review: row.2,
            qa_count: row.3,
        })
    }

    async fn recent_documents(&self, limit: i64) -> RepoResult<Vec<AdminRecentDoc>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (Uuid, String, String, DateTime<Utc>)>(
            "SELECT id, title, publish_status, created_at FROM documents \
             ORDER BY created_at DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(id, title, publish_status, created_at)| AdminRecentDoc {
                id,
                title,
                publish_status,
                created_at,
            })
            .collect())
    }
}

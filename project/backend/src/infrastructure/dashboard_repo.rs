//! 首页聚合只读仓储（SQLx **运行时** API）。
//!
//! 约束：字面量 SQL + 参数绑定（禁用 `sqlx::query!`/`query_as!` 宏，禁止 `format!` 拼 SQL）；
//! **纯只读、无事务、无写路径**；`db=None` 或连接层失败统一返回 `RepoError::Unavailable`（上层映射 503）。

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult, SchoolRepo};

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

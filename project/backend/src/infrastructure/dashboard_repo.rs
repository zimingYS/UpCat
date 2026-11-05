//! 首页聚合只读仓储（SQLx **运行时** API）。
//!
//! 约束：字面量 SQL + 参数绑定（禁用 `sqlx::query!`/`query_as!` 宏，禁止 `format!` 拼 SQL）；
//! **纯只读、无事务、无写路径**；`db=None` 或连接层失败统一返回 `RepoError::Unavailable`（上层映射 503）。
//! 行结构仅在本文件内部使用，**绝不出 infrastructure 边界**。

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::dashboard::RepairStatusCount;
use crate::domain::ports::{RepairSummaryRepo, RepoError, RepoResult, SchoolRepo};
use crate::domain::repair::RepairStatus;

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
        // 主键单表读取；无行 → None（不泄露存在性）。
        let row = sqlx::query_as::<_, (String,)>("SELECT name FROM schools WHERE id = $1")
            .bind(school_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(|(name,)| name))
    }

    async fn list_all(&self) -> RepoResult<Vec<(Uuid, String)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (Uuid, String)>("SELECT id, name FROM schools ORDER BY created_at")
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows)
    }
}

#[derive(Clone)]
pub struct SqlxRepairSummaryRepo {
    pool: Option<PgPool>,
}

impl SqlxRepairSummaryRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepairSummaryRepo for SqlxRepairSummaryRepo {
    async fn count_by_creator(&self, creator_id: Uuid) -> RepoResult<Vec<RepairStatusCount>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 一次 GROUP BY（避免逐状态 N+1）；命中既有索引
        // idx_repair_tickets_creator_status_created(creator_id, status, ...) 的前缀列。
        let rows = sqlx::query_as::<_, (String, i64)>(
            "SELECT status, COUNT(*)::bigint FROM repair_tickets \
             WHERE creator_id = $1 GROUP BY status",
        )
        .bind(creator_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            // DB CHECK 已保证取值合法；非法值防御性忽略而非导致 500。
            .filter_map(|(status, count)| {
                RepairStatus::from_str(&status).map(|status| RepairStatusCount { status, count })
            })
            .collect())
    }
}

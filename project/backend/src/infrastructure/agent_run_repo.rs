//! 智能体运行记录仓储实现（sqlx，只读）。
//!
//! 数据表：`agent_runs`（AI 引擎写入）+ `users`（发起人）。
//! Rust 侧不写这张表：运行数据的所有权归 AI 引擎，避免两边同时写导致口径分裂。

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::agent_run::{
    AgentRunFilter, AgentRunRecord, AgentRunRepo, AgentRunStats, CountItem,
};
use crate::domain::ports::{RepoError, RepoResult};

/// 运行记录仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxAgentRunRepo {
    pool: Option<PgPool>,
}

impl SqlxAgentRunRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    RepoError::Database(err.to_string())
}

#[derive(sqlx::FromRow)]
struct AgentRunRow {
    id: Uuid,
    session_id: Option<Uuid>,
    thread_id: Option<Uuid>,
    user_id: Option<Uuid>,
    user_name: Option<String>,
    intent: Option<String>,
    graph_version: Option<String>,
    node_stats: Value,
    total_tokens: i32,
    total_cost_ms: i32,
    status: String,
    created_at: DateTime<Utc>,
}

impl From<AgentRunRow> for AgentRunRecord {
    fn from(row: AgentRunRow) -> Self {
        AgentRunRecord {
            id: row.id,
            session_id: row.session_id,
            thread_id: row.thread_id,
            user_id: row.user_id,
            user_name: row.user_name,
            intent: row.intent,
            graph_version: row.graph_version,
            node_stats: row.node_stats,
            total_tokens: row.total_tokens,
            total_cost_ms: row.total_cost_ms,
            status: row.status,
            created_at: row.created_at,
        }
    }
}

/// 列表 SQL（静态字符串）。
const LIST_SQL: &str = "SELECT r.id, r.session_id, r.thread_id, r.user_id, \
        COALESCE(NULLIF(u.display_name, ''), u.username) AS user_name, \
        r.intent, r.graph_version, r.node_stats, r.total_tokens, r.total_cost_ms, \
        r.status, r.created_at \
 FROM agent_runs r LEFT JOIN users u ON u.id = r.user_id \
 WHERE ($1::text IS NULL OR r.status = $1) \
 ORDER BY r.created_at DESC LIMIT $2 OFFSET $3";

/// 计数 SQL。
const COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM agent_runs \
 WHERE ($1::text IS NULL OR status = $1)";

/// 详情 SQL。
const FIND_SQL: &str = "SELECT r.id, r.session_id, r.thread_id, r.user_id, \
        COALESCE(NULLIF(u.display_name, ''), u.username) AS user_name, \
        r.intent, r.graph_version, r.node_stats, r.total_tokens, r.total_cost_ms, \
        r.status, r.created_at \
 FROM agent_runs r LEFT JOIN users u ON u.id = r.user_id \
 WHERE r.id = $1";

#[async_trait::async_trait]
impl AgentRunRepo for SqlxAgentRunRepo {
    async fn list(&self, filter: &AgentRunFilter) -> RepoResult<Vec<AgentRunRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, AgentRunRow>(LIST_SQL)
            .bind(filter.status.as_deref())
            .bind(i64::from(filter.page_size))
            .bind(i64::from(filter.page.saturating_sub(1)) * i64::from(filter.page_size))
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(AgentRunRecord::from).collect())
    }

    async fn count(&self, filter: &AgentRunFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let total = sqlx::query_scalar::<_, i64>(COUNT_SQL)
            .bind(filter.status.as_deref())
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(total)
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<AgentRunRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, AgentRunRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(AgentRunRecord::from))
    }

    async fn stats(&self) -> RepoResult<AgentRunStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64, i64, i64)>(
            "SELECT COUNT(*)::bigint, \
                    COUNT(*) FILTER (WHERE status = 'success')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'failed')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'running')::bigint, \
                    COALESCE(AVG(total_cost_ms) FILTER (WHERE status <> 'running'), 0)::bigint, \
                    COALESCE(SUM(total_tokens), 0)::bigint \
             FROM agent_runs",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let intents = sqlx::query_as::<_, (String, i64)>(
            "SELECT COALESCE(NULLIF(intent, ''), '未分类') AS name, COUNT(*)::bigint \
             FROM agent_runs GROUP BY 1 ORDER BY 2 DESC LIMIT 10",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(AgentRunStats {
            total: row.0,
            success: row.1,
            failed: row.2,
            running: row.3,
            avg_cost_ms: row.4,
            total_tokens: row.5,
            intents: intents
                .into_iter()
                .map(|(name, count)| CountItem { name, count })
                .collect(),
        })
    }

    async fn delete(&self, id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM agent_runs WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn clear(&self, status: Option<&str>) -> RepoResult<u64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "DELETE FROM agent_runs WHERE ($1::text IS NULL OR status = $1)",
        )
        .bind(status)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(result.rows_affected())
    }
}

//! 审计日志仓储：只写非敏感元数据；失败不阻断主流程（由调用方告警）。

use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::ports::{AuditEntry, AuditRepo, RepoError, RepoResult};

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

#[derive(Clone)]
pub struct SqlxAuditRepo {
    pool: Option<PgPool>,
}

impl SqlxAuditRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuditRepo for SqlxAuditRepo {
    async fn record(&self, entry: &AuditEntry) -> RepoResult<()> {
        let pool = self.pool.as_ref().ok_or(RepoError::Unavailable)?;
        let metadata = entry
            .metadata
            .as_deref()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok());

        sqlx::query(
            "INSERT INTO audit_logs \
             (actor_id, action, resource_type, resource_id, metadata, request_id) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(entry.actor_id)
        .bind(&entry.action)
        .bind(&entry.resource_type)
        .bind(entry.resource_id)
        .bind(metadata)
        .bind(entry.request_id.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }
}

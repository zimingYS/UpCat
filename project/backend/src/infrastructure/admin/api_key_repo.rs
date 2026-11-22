//! API Key 仓储实现（sqlx）。
//!
//! 数据表：`api_keys`（密钥与余额）、`api_key_balance_logs`（变动日志）。

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::api_key::{ApiKeyPatch, ApiKeyRecord, ApiKeyRepo, BalanceLogRecord, NewApiKey};
use crate::domain::ports::{RepoError, RepoResult};

/// API Key 仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxApiKeyRepo {
    pool: Option<PgPool>,
}

impl SqlxApiKeyRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        _ => RepoError::Database(err.to_string()),
    }
}

#[derive(sqlx::FromRow)]
struct ApiKeyRow {
    id: Uuid,
    provider: String,
    masked_key: String,
    status: String,
    balance: f64,
    balance_checked_at: Option<DateTime<Utc>>,
    remark: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ApiKeyRow> for ApiKeyRecord {
    fn from(row: ApiKeyRow) -> Self {
        ApiKeyRecord {
            id: row.id,
            provider: row.provider,
            masked_key: row.masked_key,
            status: row.status,
            balance: row.balance,
            balance_checked_at: row.balance_checked_at,
            remark: row.remark,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct BalanceLogRow {
    id: Uuid,
    api_key_id: Uuid,
    provider: String,
    change_type: String,
    delta: f64,
    balance_after: f64,
    remark: Option<String>,
    created_at: DateTime<Utc>,
}

impl From<BalanceLogRow> for BalanceLogRecord {
    fn from(row: BalanceLogRow) -> Self {
        BalanceLogRecord {
            id: row.id,
            api_key_id: row.api_key_id,
            provider: row.provider,
            change_type: row.change_type,
            delta: row.delta,
            balance_after: row.balance_after,
            remark: row.remark,
            created_at: row.created_at,
        }
    }
}

const LIST_SQL: &str = "SELECT id, provider, masked_key, status, balance, balance_checked_at, remark, \
     created_at, updated_at FROM api_keys ORDER BY created_at";

const FIND_SQL: &str = "SELECT id, provider, masked_key, status, balance, balance_checked_at, remark, \
     created_at, updated_at FROM api_keys WHERE id = $1";

const BALANCE_LOGS_SQL: &str = "SELECT bl.id, bl.api_key_id, k.provider, \
     bl.change_type, bl.delta, bl.balance_after, bl.remark, bl.created_at \
     FROM api_key_balance_logs bl \
     JOIN api_keys k ON k.id = bl.api_key_id \
     ORDER BY bl.created_at DESC LIMIT $1 OFFSET $2";

const BALANCE_LOGS_COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM api_key_balance_logs";

#[async_trait::async_trait]
impl ApiKeyRepo for SqlxApiKeyRepo {
    async fn list(&self) -> RepoResult<Vec<ApiKeyRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ApiKeyRow>(LIST_SQL)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ApiKeyRecord::from).collect())
    }

    async fn count(&self) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*)::bigint FROM api_keys")
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(total)
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<ApiKeyRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ApiKeyRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(ApiKeyRecord::from))
    }

    async fn create(&self, cmd: &NewApiKey) -> RepoResult<ApiKeyRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let masked = crate::domain::api_key::mask_key(&cmd.full_key);
        let row = sqlx::query_as::<_, ApiKeyRow>(
            "INSERT INTO api_keys (provider, masked_key, full_key, status, balance, remark) \
             VALUES ($1, $2, $3, 'active', 0, $4) \
             RETURNING id, provider, masked_key, status, balance, balance_checked_at, remark, created_at, updated_at",
        )
        .bind(&cmd.provider)
        .bind(&masked)
        .bind(&cmd.full_key)
        .bind(cmd.remark.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(ApiKeyRecord::from(row))
    }

    async fn update(&self, id: Uuid, patch: &ApiKeyPatch) -> RepoResult<ApiKeyRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let masked = patch
            .full_key
            .as_deref()
            .map(crate::domain::api_key::mask_key);
        let sql = "UPDATE api_keys SET \
             provider = COALESCE($2, provider), \
             full_key = COALESCE($3, full_key), \
             masked_key = COALESCE($4, masked_key), \
             status = COALESCE($5, status), \
             remark = COALESCE($6, remark), \
             updated_at = now() \
             WHERE id = $1 \
             RETURNING id, provider, masked_key, status, balance, balance_checked_at, remark, created_at, updated_at";
        let row = sqlx::query_as::<_, ApiKeyRow>(sql)
            .bind(id)
            .bind(patch.provider.as_deref())
            .bind(patch.full_key.as_deref())
            .bind(masked.as_deref())
            .bind(patch.status.as_deref())
            .bind(patch.remark.as_deref())
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        row.map(ApiKeyRecord::from).ok_or(RepoError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM api_keys WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn balance_logs(
        &self,
        page: u32,
        page_size: u32,
    ) -> RepoResult<(Vec<BalanceLogRecord>, i64)> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, BalanceLogRow>(BALANCE_LOGS_SQL)
            .bind(i64::from(page_size))
            .bind(i64::from(page.saturating_sub(1)) * i64::from(page_size))
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        let total = sqlx::query_scalar::<_, i64>(BALANCE_LOGS_COUNT_SQL)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok((
            rows.into_iter().map(BalanceLogRecord::from).collect(),
            total,
        ))
    }

    async fn delete_balance_log(&self, id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM api_key_balance_logs WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn clear_balance_logs(&self) -> RepoResult<u64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM api_key_balance_logs")
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(result.rows_affected())
    }

    async fn full_key(&self, id: Uuid) -> RepoResult<Option<String>> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_scalar::<_, String>("SELECT full_key FROM api_keys WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)
    }

    async fn find_active_by_aliases(
        &self,
        aliases: &[String],
    ) -> RepoResult<Option<(String, String)>> {
        if aliases.is_empty() {
            return Ok(None);
        }
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (String, String)>(
            "SELECT provider, full_key FROM api_keys \
             WHERE status = 'active' AND provider = ANY($1) \
             ORDER BY updated_at DESC LIMIT 1",
        )
        .bind(aliases)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row)
    }

    async fn set_balance(&self, id: Uuid, balance: f64, status: &str) -> RepoResult<ApiKeyRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        // sqlx 0.9 要求 SQL 为 `&'static str`（动态拼接会报 E0277），故列名写全。
        let row = sqlx::query_as::<_, ApiKeyRow>(
            "UPDATE api_keys SET balance = $2, status = $3, balance_checked_at = now(), \
             updated_at = now() WHERE id = $1 \
             RETURNING id, provider, masked_key, status, balance, balance_checked_at, remark, \
             created_at, updated_at",
        )
        .bind(id)
        .bind(balance)
        .bind(status)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        row.map(ApiKeyRecord::from).ok_or(RepoError::NotFound)
    }

    async fn append_balance_log(
        &self,
        id: Uuid,
        change_type: &str,
        delta: f64,
        balance_after: f64,
        remark: Option<&str>,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "INSERT INTO api_key_balance_logs \
             (api_key_id, change_type, delta, balance_after, remark) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id)
        .bind(change_type)
        .bind(delta)
        .bind(balance_after)
        .bind(remark)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }
}

//! 入库任务仓储（SQLx 运行时 API）。
//!
//! 队列落在通用后台任务表 `tasks`（`type='knowledge_ingest'`），与《数据库设计》一致：
//! `pending/running/success/failed` 四态由 `tasks.status` 承担，阶段写 `payload.stage`，
//! 失败原因写 `error`（`CODE: message` 形式）。
//!
//! 关键约束：领取用 `FOR UPDATE SKIP LOCKED`；"片段替换 + 任务成功"在单事务内完成；
//! 心跳体现在 `updated_at`，超时任务可回收，避免进程崩溃后永久占用 `running`。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use pgvector::Vector;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::knowledge::{JobRecord, JobStage, JobStatus};
use crate::domain::ports::{IngestionJobRepo, RepoError, RepoResult, SucceededIngestion};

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

#[derive(sqlx::FromRow)]
struct JobRow {
    id: Uuid,
    document_id: Uuid,
    status: String,
    stage: Option<String>,
    attempts: i32,
    max_attempts: i32,
    error_code: Option<String>,
    error_message: Option<String>,
    next_attempt_at: Option<DateTime<Utc>>,
    heartbeat_at: Option<DateTime<Utc>>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl JobRow {
    fn into_record(self) -> Option<JobRecord> {
        Some(JobRecord {
            id: self.id,
            document_id: self.document_id,
            status: JobStatus::from_str(&self.status)?,
            stage: self.stage.as_deref().and_then(JobStage::from_str),
            attempts: self.attempts,
            max_attempts: self.max_attempts,
            error_code: self.error_code,
            error_message: self.error_message,
            next_attempt_at: self.next_attempt_at,
            heartbeat_at: self.heartbeat_at,
            started_at: self.started_at,
            finished_at: self.finished_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}

#[derive(Clone)]
pub struct SqlxJobRepo {
    pool: Option<PgPool>,
}

impl SqlxJobRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl IngestionJobRepo for SqlxJobRepo {
    async fn claim_next(&self) -> RepoResult<Option<JobRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;

        let row = sqlx::query_as::<_, JobRow>(
            "WITH picked AS ( \
                 SELECT id FROM tasks \
                 WHERE type = 'knowledge_ingest' AND status = 'pending' \
                   AND COALESCE(NULLIF(payload->>'next_attempt_at', '')::timestamptz, now()) <= now() \
                 ORDER BY created_at \
                 LIMIT 1 FOR UPDATE SKIP LOCKED \
             ) \
             UPDATE tasks t \
             SET status = 'running', attempts = t.attempts + 1, \
                 started_at = COALESCE(t.started_at, now()), updated_at = now() \
             FROM picked \
             WHERE t.id = picked.id \
             RETURNING t.id, \
                       (t.payload->>'document_id')::uuid AS document_id, \
                       'processing'::text AS status, \
                       t.payload->>'stage' AS stage, \
                       t.attempts, \
                       COALESCE((t.payload->>'max_attempts')::int, 3) AS max_attempts, \
                       NULL::text AS error_code, \
                       NULL::text AS error_message, \
                       NULL::timestamptz AS next_attempt_at, \
                       t.updated_at AS heartbeat_at, \
                       t.started_at, t.finished_at, t.created_at, t.updated_at",
        )
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

        let Some(row) = row else {
            return Ok(None);
        };

        sqlx::query(
            "UPDATE documents SET processing_status = 'processing', updated_at = now() \
             WHERE id = $1 AND processing_status <> 'processing'",
        )
        .bind(row.document_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;

        Ok(row.into_record())
    }

    async fn heartbeat(&self, job_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query("UPDATE tasks SET updated_at = now() WHERE id = $1")
            .bind(job_id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(())
    }

    async fn advance_stage(&self, job_id: Uuid, stage: JobStage) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "UPDATE tasks SET payload = jsonb_set(payload, '{stage}', to_jsonb($2::text)), \
                    updated_at = now() \
             WHERE id = $1",
        )
        .bind(job_id)
        .bind(stage.as_str())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn mark_succeeded(&self, input: &SucceededIngestion) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 旧片段软失效（保留历史，不物理删除）。
        sqlx::query(
            "UPDATE document_chunks SET superseded_at = now() \
             WHERE document_id = $1 AND superseded_at IS NULL",
        )
        .bind(input.document_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        for chunk in &input.chunks {
            let embedding = chunk.embedding.clone().map(Vector::from);
            sqlx::query(
                "INSERT INTO document_chunks \
                 (document_id, document_version, chunk_index, content, heading_path, article_no, \
                  page_no, embedding, embedding_model, embedding_dimensions) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
            )
            .bind(input.document_id)
            .bind(input.document_version.as_deref())
            .bind(chunk.chunk_index)
            .bind(&chunk.content)
            .bind(chunk.heading_path.as_deref())
            .bind(chunk.article_no.as_deref())
            .bind(chunk.page_no)
            .bind(embedding)
            .bind(chunk.embedding_model.as_deref())
            .bind(chunk.embedding_dimensions)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        sqlx::query("UPDATE documents SET processing_status = 'succeeded', updated_at = now() WHERE id = $1")
            .bind(input.document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        sqlx::query(
            "UPDATE tasks SET status = 'success', finished_at = now(), updated_at = now(), \
                    error = NULL, idempotency_key = NULL, \
                    result = jsonb_build_object('chunks', $2::int) \
             WHERE id = $1",
        )
        .bind(input.job_id)
        .bind(input.chunks.len() as i32)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn mark_failed(
        &self,
        job_id: Uuid,
        document_id: Uuid,
        error_code: &str,
        error_message: &str,
        retryable: bool,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let state: Option<(i32, i32)> = sqlx::query_as(
            "SELECT attempts, COALESCE((payload->>'max_attempts')::int, 3) \
             FROM tasks WHERE id = $1 FOR UPDATE",
        )
        .bind(job_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let Some((attempts, max_attempts)) = state else {
            return Err(RepoError::NotFound);
        };

        let detail = format!("{error_code}: {error_message}");
        let will_retry = retryable && attempts < max_attempts;

        if will_retry {
            // 指数退避：5s、10s、20s…（写进 payload，领取时判断）。
            let delay_secs = 5_i64.saturating_mul(1_i64 << (attempts.clamp(0, 5) as u32));
            sqlx::query(
                "UPDATE tasks SET status = 'pending', error = $2, updated_at = now(), \
                        payload = jsonb_set(payload, '{next_attempt_at}', \
                            to_jsonb((now() + make_interval(secs => $3))::text)) \
                 WHERE id = $1",
            )
            .bind(job_id)
            .bind(&detail)
            .bind(delay_secs as f64)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

            sqlx::query(
                "UPDATE documents SET processing_status = 'uploaded', updated_at = now() WHERE id = $1",
            )
            .bind(document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        } else {
            sqlx::query(
                "UPDATE tasks SET status = 'failed', error = $2, finished_at = now(), \
                        updated_at = now(), idempotency_key = NULL \
                 WHERE id = $1",
            )
            .bind(job_id)
            .bind(&detail)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

            sqlx::query(
                "UPDATE documents SET processing_status = 'failed', updated_at = now() WHERE id = $1",
            )
            .bind(document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn reclaim_stale(&self, stale_seconds: u64) -> RepoResult<usize> {
        let pool = pool_or_unavailable(&self.pool)?;
        let done = sqlx::query(
            "UPDATE tasks SET status = 'pending', updated_at = now(), \
                    error = 'INGESTION_TIMEOUT: 任务心跳超时，已重新排队' \
             WHERE type = 'knowledge_ingest' AND status = 'running' \
               AND updated_at < now() - make_interval(secs => $1)",
        )
        .bind(stale_seconds as f64)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(done.rows_affected() as usize)
    }
}

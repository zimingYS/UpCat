//! 入库任务仓储（SQLx 运行时 API）。
//!
//! 关键约束：领取使用 `FOR UPDATE SKIP LOCKED`；"片段替换 + 任务成功"在单事务内完成；
//! 心跳过期任务可回收，避免进程崩溃后永久占用 `processing`。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use pgvector::Vector;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::knowledge::{JobRecord, JobStage, JobStatus, ProcessingStatus};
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

const JOB_COLUMNS: &str = "id, document_id, status, stage, attempts, max_attempts, error_code, \
     error_message, next_attempt_at, heartbeat_at, started_at, finished_at, created_at, updated_at";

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
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let found = sqlx::query_as::<_, JobRow>(
            "SELECT id, document_id, status, stage, attempts, max_attempts, error_code, \
                    error_message, next_attempt_at, heartbeat_at, started_at, finished_at, \
                    created_at, updated_at \
             FROM ingestion_jobs \
             WHERE status = 'queued' AND (next_attempt_at IS NULL OR next_attempt_at <= now()) \
             ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED",
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let Some(job) = found else {
            tx.commit().await.map_err(map_db_error)?;
            return Ok(None);
        };

        let row = sqlx::query_as::<_, JobRow>(
            "UPDATE ingestion_jobs SET status = 'processing', attempts = attempts + 1, \
                    started_at = COALESCE(started_at, now()), heartbeat_at = now(), \
                    updated_at = now() \
             WHERE id = $1 \
             RETURNING id, document_id, status, stage, attempts, max_attempts, error_code, \
                       error_message, next_attempt_at, heartbeat_at, started_at, finished_at, \
                       created_at, updated_at",
        )
        .bind(job.id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query(
            "UPDATE documents SET processing_status = 'processing', updated_at = now() WHERE id = $1",
        )
        .bind(row.document_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(row.into_record())
    }

    async fn heartbeat(&self, job_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "UPDATE ingestion_jobs SET heartbeat_at = now(), updated_at = now() WHERE id = $1",
        )
        .bind(job_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn advance_stage(&self, job_id: Uuid, stage: JobStage) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "UPDATE ingestion_jobs SET stage = $2, heartbeat_at = now(), updated_at = now() \
             WHERE id = $1 AND status = 'processing'",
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

        sqlx::query(
            "UPDATE document_chunks SET superseded_at = now() \
             WHERE document_id = $1 AND superseded_at IS NULL",
        )
        .bind(input.document_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        for chunk in &input.chunks {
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
            .bind(Vector::from(chunk.embedding.clone()))
            .bind(&chunk.embedding_model)
            .bind(chunk.embedding_dimensions)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        sqlx::query(
            "UPDATE documents SET processing_status = 'succeeded', updated_at = now() WHERE id = $1",
        )
        .bind(input.document_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query(
            "UPDATE ingestion_jobs SET status = 'succeeded', stage = 'finalizing', \
                    error_code = NULL, error_message = NULL, finished_at = now(), \
                    heartbeat_at = now(), updated_at = now() \
             WHERE id = $1",
        )
        .bind(input.job_id)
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

        let row: Option<(i32, i32)> = sqlx::query_as(
            "SELECT attempts, max_attempts FROM ingestion_jobs WHERE id = $1 FOR UPDATE",
        )
        .bind(job_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let Some((attempts, max_attempts)) = row else {
            tx.commit().await.map_err(map_db_error)?;
            return Ok(());
        };

        let retry = retryable && attempts < max_attempts;
        if retry {
            sqlx::query(
                "UPDATE ingestion_jobs SET status = 'queued', error_code = $2, error_message = $3, \
                        next_attempt_at = now() + make_interval(secs => 30.0 * attempts), \
                        heartbeat_at = NULL, updated_at = now() \
                 WHERE id = $1",
            )
            .bind(job_id)
            .bind(error_code)
            .bind(error_message)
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
                "UPDATE ingestion_jobs SET status = 'failed', error_code = $2, error_message = $3, \
                        finished_at = now(), updated_at = now() \
                 WHERE id = $1",
            )
            .bind(job_id)
            .bind(error_code)
            .bind(error_message)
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
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let requeued: Vec<(Uuid,)> = sqlx::query_as(
            "UPDATE ingestion_jobs SET status = 'queued', error_code = 'INGESTION_TIMEOUT', \
                    error_message = '心跳超时，任务重新排队', \
                    next_attempt_at = now() + make_interval(secs => 30.0 * attempts), \
                    heartbeat_at = NULL, updated_at = now() \
             WHERE status = 'processing' \
               AND heartbeat_at IS NOT NULL \
               AND heartbeat_at < now() - make_interval(secs => $1::double precision) \
               AND attempts < max_attempts \
             RETURNING document_id",
        )
        .bind(stale_seconds as f64)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        for (document_id,) in &requeued {
            sqlx::query(
                "UPDATE documents SET processing_status = 'uploaded', updated_at = now() WHERE id = $1",
            )
            .bind(document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        let failed: Vec<(Uuid,)> = sqlx::query_as(
            "UPDATE ingestion_jobs SET status = 'failed', error_code = 'INGESTION_TIMEOUT', \
                    error_message = '心跳超时，已达到最大尝试次数', finished_at = now(), \
                    updated_at = now() \
             WHERE status = 'processing' \
               AND heartbeat_at IS NOT NULL \
               AND heartbeat_at < now() - make_interval(secs => $1::double precision) \
             RETURNING document_id",
        )
        .bind(stale_seconds as f64)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        for (document_id,) in &failed {
            sqlx::query(
                "UPDATE documents SET processing_status = 'failed', updated_at = now() WHERE id = $1",
            )
            .bind(document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        let _ = ProcessingStatus::Failed;
        Ok(requeued.len() + failed.len())
    }
}

#[allow(dead_code)]
fn _assert_job_columns_used() {
    let _ = JOB_COLUMNS;
}

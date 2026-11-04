//! 知识库文档仓储（SQLx 运行时 API）。
//!
//! `db=None` 或连接层失败统一 `RepoError::Unavailable`；SQL 全部参数绑定，
//! 不拼接用户输入；事务边界在仓储内（建文档 + 建任务、发布/归档条件更新）。

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::knowledge::{
    DocumentFilter, DocumentRecord, DocumentScope, JobRecord, JobStage, JobStatus,
    ProcessingStatus, PublishStatus,
};
use crate::domain::ports::{
    CreatedDocument, KnowledgeRepo, NewDocument, Page, PageResult, RepoError, RepoResult,
    StateOutcome,
};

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

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    id: Uuid,
    school_id: Uuid,
    campus_id: Option<Uuid>,
    title: String,
    document_no: Option<String>,
    issuing_authority: String,
    version_label: Option<String>,
    original_file_name: String,
    storage_key: String,
    file_hash: String,
    mime_type: String,
    file_ext: String,
    size_bytes: i64,
    processing_status: String,
    publish_status: String,
    effective_from: Option<NaiveDate>,
    effective_to: Option<NaiveDate>,
    uploaded_by: Uuid,
    published_by: Option<Uuid>,
    published_at: Option<DateTime<Utc>>,
    archived_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl DocumentRow {
    fn into_record(self) -> Option<DocumentRecord> {
        Some(DocumentRecord {
            id: self.id,
            school_id: self.school_id,
            campus_id: self.campus_id,
            title: self.title,
            document_no: self.document_no,
            issuing_authority: self.issuing_authority,
            version_label: self.version_label,
            original_file_name: self.original_file_name,
            storage_key: self.storage_key,
            file_hash: self.file_hash,
            mime_type: self.mime_type,
            file_ext: self.file_ext,
            size_bytes: self.size_bytes,
            processing_status: ProcessingStatus::from_str(&self.processing_status)?,
            publish_status: PublishStatus::from_str(&self.publish_status)?,
            effective_from: self.effective_from,
            effective_to: self.effective_to,
            uploaded_by: self.uploaded_by,
            published_by: self.published_by,
            published_at: self.published_at,
            archived_at: self.archived_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}

const DOCUMENT_COLUMNS: &str = "id, school_id, campus_id, title, document_no, issuing_authority, \
     version_label, original_file_name, storage_key, file_hash, mime_type, file_ext, size_bytes, \
     processing_status, publish_status, effective_from, effective_to, uploaded_by, published_by, \
     published_at, archived_at, created_at, updated_at";

#[derive(Clone)]
pub struct SqlxKnowledgeRepo {
    pool: Option<PgPool>,
}

impl SqlxKnowledgeRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl KnowledgeRepo for SqlxKnowledgeRepo {
    async fn create_with_job(
        &self,
        document: &NewDocument,
        max_attempts: i32,
    ) -> RepoResult<CreatedDocument> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let inserted = sqlx::query_as::<_, (Uuid,)>(
            "INSERT INTO documents \
             (school_id, campus_id, title, document_no, issuing_authority, version_label, \
              original_file_name, storage_key, file_hash, mime_type, file_ext, size_bytes, \
              processing_status, publish_status, effective_from, effective_to, uploaded_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, \
                     'uploaded', 'pending_review', $13, $14, $15) \
             RETURNING id",
        )
        .bind(document.school_id)
        .bind(document.campus_id)
        .bind(&document.title)
        .bind(document.document_no.as_deref())
        .bind(&document.issuing_authority)
        .bind(document.version_label.as_deref())
        .bind(&document.original_file_name)
        .bind(&document.storage_key)
        .bind(&document.file_hash)
        .bind(&document.mime_type)
        .bind(&document.file_ext)
        .bind(document.size_bytes)
        .bind(document.effective_from)
        .bind(document.effective_to)
        .bind(document.uploaded_by)
        .fetch_optional(&mut *tx)
        .await;

        let document_id = match inserted {
            Ok(Some((id,))) => id,
            Ok(None) => return Err(RepoError::Conflict),
            Err(err) if is_unique_violation(&err) => return Err(RepoError::Conflict),
            Err(err) => return Err(map_db_error(err)),
        };

        let job_id: Uuid = sqlx::query_scalar(
            "INSERT INTO ingestion_jobs (document_id, status, max_attempts) \
             VALUES ($1, 'queued', $2) RETURNING id",
        )
        .bind(document_id)
        .bind(max_attempts)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(CreatedDocument {
            document_id,
            job_id,
        })
    }

    async fn find_by_id(&self, document_id: Uuid) -> RepoResult<Option<DocumentRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, DocumentRow>(
            "SELECT id, school_id, campus_id, title, document_no, issuing_authority, \
                    version_label, original_file_name, storage_key, file_hash, mime_type, file_ext, \
                    size_bytes, processing_status, publish_status, effective_from, effective_to, \
                    uploaded_by, published_by, published_at, archived_at, created_at, updated_at \
             FROM documents WHERE id = $1",
        )
        .bind(document_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.and_then(DocumentRow::into_record))
    }

    async fn list_by_scope(
        &self,
        scope: &DocumentScope,
        filter: &DocumentFilter,
        page: Page,
    ) -> RepoResult<PageResult<DocumentRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let status = filter.status.map(|value| value.as_str());
        let keyword = filter.keyword.as_deref();

        let rows = sqlx::query_as::<_, DocumentRow>(
            "SELECT id, school_id, campus_id, title, document_no, issuing_authority, \
                    version_label, original_file_name, storage_key, file_hash, mime_type, file_ext, \
                    size_bytes, processing_status, publish_status, effective_from, effective_to, \
                    uploaded_by, published_by, published_at, archived_at, created_at, updated_at \
             FROM documents \
             WHERE ($1::uuid[] IS NULL OR school_id = ANY($1)) \
               AND ($2::uuid[] IS NULL OR campus_id = ANY($2)) \
               AND ($3::uuid IS NULL OR school_id = $3) \
               AND ($4::uuid IS NULL OR campus_id = $4) \
               AND ($5::text IS NULL OR title ILIKE ('%' || $5 || '%') \
                    OR document_no ILIKE ('%' || $5 || '%')) \
               AND ($6::date IS NULL OR ((effective_from IS NULL OR effective_from <= $6) \
                    AND (effective_to IS NULL OR effective_to >= $6))) \
               AND ($7::text IS NULL OR CASE $7 \
                    WHEN 'failed' THEN processing_status = 'failed' \
                    WHEN 'processing' THEN processing_status = 'processing' \
                    WHEN 'uploaded' THEN processing_status = 'uploaded' \
                    WHEN 'pending_review' THEN (processing_status = 'succeeded' AND publish_status = 'pending_review') \
                    WHEN 'published' THEN (processing_status = 'succeeded' AND publish_status = 'published') \
                    WHEN 'archived' THEN (processing_status = 'succeeded' AND publish_status = 'archived') \
                    ELSE FALSE END) \
             ORDER BY created_at DESC LIMIT $8 OFFSET $9",
        )
        .bind(scope.school_ids.as_deref())
        .bind(scope.campus_ids.as_deref())
        .bind(filter.school_id)
        .bind(filter.campus_id)
        .bind(keyword)
        .bind(filter.effective_date)
        .bind(status)
        .bind(i64::from(page.page_size))
        .bind(page.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM documents \
             WHERE ($1::uuid[] IS NULL OR school_id = ANY($1)) \
               AND ($2::uuid[] IS NULL OR campus_id = ANY($2)) \
               AND ($3::uuid IS NULL OR school_id = $3) \
               AND ($4::uuid IS NULL OR campus_id = $4) \
               AND ($5::text IS NULL OR title ILIKE ('%' || $5 || '%') \
                    OR document_no ILIKE ('%' || $5 || '%')) \
               AND ($6::date IS NULL OR ((effective_from IS NULL OR effective_from <= $6) \
                    AND (effective_to IS NULL OR effective_to >= $6))) \
               AND ($7::text IS NULL OR CASE $7 \
                    WHEN 'failed' THEN processing_status = 'failed' \
                    WHEN 'processing' THEN processing_status = 'processing' \
                    WHEN 'uploaded' THEN processing_status = 'uploaded' \
                    WHEN 'pending_review' THEN (processing_status = 'succeeded' AND publish_status = 'pending_review') \
                    WHEN 'published' THEN (processing_status = 'succeeded' AND publish_status = 'published') \
                    WHEN 'archived' THEN (processing_status = 'succeeded' AND publish_status = 'archived') \
                    ELSE FALSE END)",
        )
        .bind(scope.school_ids.as_deref())
        .bind(scope.campus_ids.as_deref())
        .bind(filter.school_id)
        .bind(filter.campus_id)
        .bind(keyword)
        .bind(filter.effective_date)
        .bind(status)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        Ok(PageResult {
            items: rows
                .into_iter()
                .filter_map(DocumentRow::into_record)
                .collect(),
            total,
        })
    }

    async fn count_active_chunks(&self, document_id: Uuid) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM document_chunks \
             WHERE document_id = $1 AND superseded_at IS NULL",
        )
        .bind(document_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)
    }

    async fn list_chunks(
        &self,
        document_id: Uuid,
    ) -> RepoResult<Vec<crate::domain::knowledge::ChunkRecord>> {
        use crate::domain::knowledge::ChunkRecord;

        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                i32,
                String,
                Option<String>,
                Option<String>,
                Option<i32>,
                Option<String>,
                Option<i32>,
                Option<DateTime<Utc>>,
                DateTime<Utc>,
            ),
        >(
            "SELECT id, document_id, chunk_index, content, heading_path, article_no, page_no, \
                    embedding_model, embedding_dimensions, superseded_at, created_at \
             FROM document_chunks \
             WHERE document_id = $1 AND superseded_at IS NULL ORDER BY chunk_index",
        )
        .bind(document_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(
                |(
                    id,
                    document_id,
                    chunk_index,
                    content,
                    heading_path,
                    article_no,
                    page_no,
                    embedding_model,
                    embedding_dimensions,
                    superseded_at,
                    created_at,
                )| ChunkRecord {
                    id,
                    document_id,
                    chunk_index,
                    content,
                    heading_path,
                    article_no,
                    page_no,
                    embedding: None,
                    embedding_model,
                    embedding_dimensions,
                    superseded_at,
                    created_at,
                },
            )
            .collect())
    }

    async fn latest_job(&self, document_id: Uuid) -> RepoResult<Option<JobRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, JobRow>(
            "SELECT id, document_id, status, stage, attempts, max_attempts, error_code, \
                    error_message, next_attempt_at, heartbeat_at, started_at, finished_at, \
                    created_at, updated_at \
             FROM ingestion_jobs WHERE document_id = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(document_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.and_then(JobRow::into_record))
    }

    async fn apply_publish(&self, document_id: Uuid, actor_id: Uuid) -> RepoResult<StateOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let updated = sqlx::query(
            "UPDATE documents SET publish_status = 'published', published_by = $2, \
                    published_at = now(), archived_at = NULL, updated_at = now() \
             WHERE id = $1 AND processing_status = 'succeeded' AND publish_status = 'pending_review'",
        )
        .bind(document_id)
        .bind(actor_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;

        if updated.rows_affected() > 0 {
            return Ok(StateOutcome::Applied);
        }

        let current: Option<(String, String)> =
            sqlx::query_as("SELECT processing_status, publish_status FROM documents WHERE id = $1")
                .bind(document_id)
                .fetch_optional(pool)
                .await
                .map_err(map_db_error)?;

        Ok(match current {
            None => StateOutcome::NotFound,
            Some((_, publish)) if publish == "published" => StateOutcome::AlreadyInState,
            Some(_) => StateOutcome::Conflict,
        })
    }

    async fn apply_archive(&self, document_id: Uuid, actor_id: Uuid) -> RepoResult<StateOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let updated = sqlx::query(
            "UPDATE documents SET publish_status = 'archived', archived_at = now(), updated_at = now() \
             WHERE id = $1 AND publish_status = 'published'",
        )
        .bind(document_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;

        if updated.rows_affected() > 0 {
            return Ok(StateOutcome::Applied);
        }

        let current: Option<(String,)> =
            sqlx::query_as("SELECT publish_status FROM documents WHERE id = $1")
                .bind(document_id)
                .fetch_optional(pool)
                .await
                .map_err(map_db_error)?;

        let _ = actor_id;
        Ok(match current {
            None => StateOutcome::NotFound,
            Some((publish,)) if publish == "archived" => StateOutcome::AlreadyInState,
            Some(_) => StateOutcome::Conflict,
        })
    }

    async fn create_reprocess_job(&self, document_id: Uuid, max_attempts: i32) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let job_id: Uuid = sqlx::query_scalar(
            "INSERT INTO ingestion_jobs (document_id, status, max_attempts) \
             VALUES ($1, 'queued', $2) RETURNING id",
        )
        .bind(document_id)
        .bind(max_attempts)
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| {
            if is_unique_violation(&err) {
                RepoError::Conflict
            } else {
                map_db_error(err)
            }
        })?;

        sqlx::query(
            "UPDATE documents SET processing_status = 'uploaded', updated_at = now() WHERE id = $1",
        )
        .bind(document_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(job_id)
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

#[allow(dead_code)]
fn _assert_document_columns_used() {
    let _ = DOCUMENT_COLUMNS;
}

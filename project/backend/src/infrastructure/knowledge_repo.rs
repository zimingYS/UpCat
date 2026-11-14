//! 知识库文档仓储（SQLx 运行时 API）。
//!
//! 表结构对齐 0010/0011/0014 迁移：
//! - `documents` 已脱离校区概念（0010 删除 `campus_id`），新增 `category`/`source_type`；
//! - 入库任务统一落 `tasks(type='knowledge_ingest')`（0011 删除 `ingestion_jobs`），
//!   通过 `idempotency_key='ingest:<document_id>'` 保证同一文档同时只有一个进行中任务，
//!   任务结束时清空该键，历史任务得以保留；
//! - `db=None` 或连接层失败统一 `RepoError::Unavailable`；SQL 全部参数绑定。

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use pgvector::Vector;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::knowledge::{
    CategoryCount, ChunkRecord, DocumentFilter, DocumentRecord, DocumentStats, JobRecord, JobStage,
    JobStatus, PendingEmbedding, ProcessingStatus, PublishStatus, RetrievalHit,
};
use crate::domain::ports::{
    CreatedDocument, DocumentMetadataUpdate, DocumentWithStats, KnowledgeRepo, NewDocument, Page,
    PageResult, RepoError, RepoResult, RetrievalFilter, StateOutcome,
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
    title: String,
    category: String,
    source_type: String,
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
            title: self.title,
            category: self.category,
            source_type: self.source_type,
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

#[derive(sqlx::FromRow)]
struct DocumentWithStatsRow {
    #[sqlx(flatten)]
    document: DocumentRow,
    chunk_count: i64,
    char_count: i64,
    embedded_count: i64,
}

/// 文档列（`d` 为 documents 别名）。
///
/// 用 `macro_rules!` 而不是 `const`：sqlx 0.9 只接受 `&'static str`，
/// `concat!` 拼接字面量既能保证"列清单只写一次"，又不需要 `AssertSqlSafe`。
macro_rules! document_columns {
    () => {
        "d.id, d.title, d.category, d.source_type, d.document_no, \
         d.issuing_authority, d.version_label, d.original_file_name, d.storage_key, \
         d.file_hash, d.mime_type, d.file_ext, d.size_bytes, d.processing_status, \
         d.publish_status, d.effective_from, d.effective_to, d.uploaded_by, \
         d.published_by, d.published_at, d.archived_at, d.created_at, d.updated_at"
    };
}

/// 列表/详情共用的过滤条件（与 `DocumentFilter` 一一对应）。
macro_rules! document_where {
    () => {
        "($1::text IS NULL OR d.category = $1) \
               AND ($2::text IS NULL OR d.title ILIKE ('%' || $2 || '%') \
                    OR d.document_no ILIKE ('%' || $2 || '%') \
                    OR d.issuing_authority ILIKE ('%' || $2 || '%')) \
               AND ($3::date IS NULL OR ((d.effective_from IS NULL OR d.effective_from <= $3) \
                    AND (d.effective_to IS NULL OR d.effective_to >= $3))) \
               AND ($4::text IS NULL OR CASE $4 \
                    WHEN 'failed' THEN d.processing_status = 'failed' \
                    WHEN 'processing' THEN d.processing_status = 'processing' \
                    WHEN 'uploaded' THEN d.processing_status = 'uploaded' \
                    WHEN 'pending_review' THEN (d.processing_status = 'succeeded' AND d.publish_status = 'pending_review') \
                    WHEN 'published' THEN (d.processing_status = 'succeeded' AND d.publish_status = 'published') \
                    WHEN 'archived' THEN (d.processing_status = 'succeeded' AND d.publish_status = 'archived') \
                    ELSE FALSE END)"
    };
}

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
             (article_id, title, category, source_type, document_no, issuing_authority, \
              version_label, original_file_name, storage_key, file_hash, mime_type, file_ext, \
              size_bytes, processing_status, publish_status, effective_from, effective_to, \
              uploaded_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, \
                     $13, 'uploaded', 'pending_review', $14, $15, $16) \
             RETURNING id",
        )
        .bind(document.article_id)
        .bind(&document.title)
        .bind(&document.category)
        .bind(if document.article_id.is_some() {
            "article"
        } else {
            "upload"
        })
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

        let job_id = insert_ingest_task(&mut tx, document_id, max_attempts).await?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(CreatedDocument {
            document_id,
            job_id,
        })
    }

    async fn find_by_id(&self, document_id: Uuid) -> RepoResult<Option<DocumentRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, DocumentRow>(concat!(
            "SELECT ",
            document_columns!(),
            " FROM documents d WHERE d.id = $1"
        ))
        .bind(document_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.and_then(DocumentRow::into_record))
    }

    async fn find_by_article(&self, article_id: Uuid) -> RepoResult<Option<DocumentRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, DocumentRow>(concat!(
            "SELECT ",
            document_columns!(),
            " FROM documents d WHERE d.article_id = $1 LIMIT 1"
        ))
        .bind(article_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.and_then(DocumentRow::into_record))
    }

    async fn list_documents(
        &self,
        filter: &DocumentFilter,
        page: Page,
    ) -> RepoResult<PageResult<DocumentWithStats>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let status = filter.status.map(|value| value.as_str());
        let keyword = filter.keyword.as_deref().filter(|v| !v.trim().is_empty());
        let category = filter.category.as_deref().filter(|v| !v.trim().is_empty());

        let rows = sqlx::query_as::<_, DocumentWithStatsRow>(concat!(
            "SELECT ",
            document_columns!(),
            ", COALESCE(s.chunk_count, 0) AS chunk_count, \
                    COALESCE(s.char_count, 0) AS char_count, \
                    COALESCE(s.embedded_count, 0) AS embedded_count \
             FROM documents d \
             LEFT JOIN LATERAL ( \
                 SELECT COUNT(*) AS chunk_count, \
                        COALESCE(SUM(char_length(content)), 0)::bigint AS char_count, \
                        COUNT(*) FILTER (WHERE embedding IS NOT NULL) AS embedded_count \
                 FROM document_chunks dc \
                 WHERE dc.document_id = d.id AND dc.superseded_at IS NULL \
             ) s ON TRUE \
             WHERE ",
            document_where!(),
            " ORDER BY d.created_at DESC LIMIT $5 OFFSET $6"
        ))
        .bind(category)
        .bind(keyword)
        .bind(filter.effective_date)
        .bind(status)
        .bind(i64::from(page.page_size))
        .bind(page.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let total: i64 = sqlx::query_scalar(concat!(
            "SELECT COUNT(*) FROM documents d WHERE ",
            document_where!()
        ))
        .bind(category)
        .bind(keyword)
        .bind(filter.effective_date)
        .bind(status)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        Ok(PageResult {
            items: rows
                .into_iter()
                .filter_map(|row| {
                    row.document
                        .into_record()
                        .map(|document| DocumentWithStats {
                            document,
                            chunk_count: row.chunk_count,
                            char_count: row.char_count,
                            embedded_count: row.embedded_count,
                        })
                })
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

    async fn list_chunks(&self, document_id: Uuid) -> RepoResult<Vec<ChunkRecord>> {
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
            "SELECT id, \
                    (payload->>'document_id')::uuid AS document_id, \
                    CASE status WHEN 'pending' THEN 'queued' WHEN 'running' THEN 'processing' \
                                WHEN 'success' THEN 'succeeded' ELSE 'failed' END AS status, \
                    payload->>'stage' AS stage, \
                    attempts, \
                    COALESCE((payload->>'max_attempts')::int, 3) AS max_attempts, \
                    CASE WHEN error IS NULL THEN NULL ELSE split_part(error, ':', 1) END AS error_code, \
                    error AS error_message, \
                    NULLIF(payload->>'next_attempt_at', '')::timestamptz AS next_attempt_at, \
                    updated_at AS heartbeat_at, \
                    started_at, finished_at, created_at, updated_at \
             FROM tasks \
             WHERE type = 'knowledge_ingest' AND payload->>'document_id' = $1 \
             ORDER BY created_at DESC LIMIT 1",
        )
        .bind(document_id.to_string())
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
             WHERE id = $1 AND processing_status = 'succeeded' \
               AND publish_status IN ('pending_review', 'archived')",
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
        let _ = actor_id;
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

        Ok(match current {
            None => StateOutcome::NotFound,
            Some((publish,)) if publish == "archived" => StateOutcome::AlreadyInState,
            Some(_) => StateOutcome::Conflict,
        })
    }

    async fn create_reprocess_job(&self, document_id: Uuid, max_attempts: i32) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM documents WHERE id = $1")
            .bind(document_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        if exists.is_none() {
            return Err(RepoError::NotFound);
        }

        let job_id = insert_ingest_task(&mut tx, document_id, max_attempts).await?;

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

    async fn update_metadata(&self, input: &DocumentMetadataUpdate) -> RepoResult<StateOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE documents SET title = $2, category = $3, issuing_authority = $4, \
                    document_no = $5, version_label = $6, effective_from = $7, effective_to = $8, \
                    updated_at = now() \
             WHERE id = $1",
        )
        .bind(input.document_id)
        .bind(&input.title)
        .bind(&input.category)
        .bind(&input.issuing_authority)
        .bind(input.document_no.as_deref())
        .bind(input.version_label.as_deref())
        .bind(input.effective_from)
        .bind(input.effective_to)
        .execute(pool)
        .await;

        match result {
            Ok(done) if done.rows_affected() > 0 => Ok(StateOutcome::Applied),
            Ok(_) => Ok(StateOutcome::NotFound),
            Err(err) if is_unique_violation(&err) => Err(RepoError::Conflict),
            Err(err) => Err(map_db_error(err)),
        }
    }

    async fn delete_document(&self, document_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        sqlx::query("DELETE FROM document_chunks WHERE document_id = $1")
            .bind(document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        sqlx::query(
            "DELETE FROM tasks WHERE type = 'knowledge_ingest' AND payload->>'document_id' = $1",
        )
        .bind(document_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let done = sqlx::query("DELETE FROM documents WHERE id = $1")
            .bind(document_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(done.rows_affected() > 0)
    }

    async fn stats(&self) -> RepoResult<DocumentStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let counts: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT COUNT(*), \
                    COUNT(*) FILTER (WHERE processing_status = 'succeeded' AND publish_status = 'published'), \
                    COUNT(*) FILTER (WHERE processing_status = 'succeeded' AND publish_status = 'pending_review'), \
                    COUNT(*) FILTER (WHERE processing_status IN ('uploaded', 'processing')), \
                    COUNT(*) FILTER (WHERE processing_status = 'failed'), \
                    COUNT(*) FILTER (WHERE processing_status = 'succeeded' AND publish_status = 'archived') \
             FROM documents",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let chunk_counts: (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE superseded_at IS NULL), \
                    COUNT(*) FILTER (WHERE superseded_at IS NULL AND embedding IS NOT NULL) \
             FROM document_chunks",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let rows: Vec<(String, i64, i64)> = sqlx::query_as(
            "SELECT category, COUNT(*), \
                    COUNT(*) FILTER (WHERE processing_status = 'succeeded' AND publish_status = 'published') \
             FROM documents GROUP BY category ORDER BY COUNT(*) DESC, category",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(DocumentStats {
            total: counts.0,
            published: counts.1,
            pending_review: counts.2,
            processing: counts.3,
            failed: counts.4,
            archived: counts.5,
            chunk_total: chunk_counts.0,
            embedded_chunk_total: chunk_counts.1,
            by_category: rows
                .into_iter()
                .map(|(category, total, published)| CategoryCount {
                    category,
                    total,
                    published,
                })
                .collect(),
        })
    }

    async fn search_chunks(&self, filter: &RetrievalFilter) -> RepoResult<Vec<RetrievalHit>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let categories = filter.categories.clone();

        let rows = match filter.query_vec.as_ref() {
            Some(vector) => {
                let query_vec = Vector::from(vector.clone());
                sqlx::query_as::<_, RetrievalHitRow>(
                    "SELECT dc.id AS chunk_id, dc.document_id, d.title AS document_title, \
                            d.category, d.source_type, dc.heading_path, \
                            left(dc.content, 240) AS excerpt, \
                            (1 - (dc.embedding <=> $1))::real AS score \
                     FROM document_chunks dc \
                     JOIN documents d ON d.id = dc.document_id \
                     WHERE dc.superseded_at IS NULL AND dc.embedding IS NOT NULL \
                       AND ($2 OR d.publish_status = 'published') \
                       AND (cardinality($3::text[]) = 0 OR d.category = ANY($3)) \
                     ORDER BY dc.embedding <=> $1 LIMIT $4",
                )
                .bind(query_vec)
                .bind(filter.include_unpublished)
                .bind(&categories)
                .bind(filter.limit)
                .fetch_all(pool)
                .await
            }
            None => {
                // 中文无分词器：4 字滑窗 + word_similarity 做召回（见 application::keyword_windows）。
                let keyword = filter.keyword.clone().unwrap_or_default();
                let windows = filter.keywords.clone();
                sqlx::query_as::<_, RetrievalHitRow>(
                    "SELECT dc.id AS chunk_id, dc.document_id, d.title AS document_title, \
                            d.category, d.source_type, dc.heading_path, \
                            left(dc.content, 240) AS excerpt, \
                            GREATEST( \
                                COALESCE((SELECT MAX(word_similarity(w, dc.content)) \
                                          FROM unnest($5::text[]) AS w), 0), \
                                COALESCE((SELECT MAX(word_similarity(w, d.title)) \
                                          FROM unnest($5::text[]) AS w), 0) * 0.9, \
                                similarity($1, d.title) \
                            )::real AS score \
                     FROM document_chunks dc \
                     JOIN documents d ON d.id = dc.document_id \
                     WHERE dc.superseded_at IS NULL \
                       AND ($2 OR d.publish_status = 'published') \
                       AND (cardinality($3::text[]) = 0 OR d.category = ANY($3)) \
                       AND (EXISTS (SELECT 1 FROM unnest($5::text[]) AS w \
                                    WHERE word_similarity(w, dc.content) > 0.5) \
                            OR EXISTS (SELECT 1 FROM unnest($5::text[]) AS w \
                                       WHERE word_similarity(w, d.title) > 0.5) \
                            OR dc.content ILIKE ('%' || $1 || '%') \
                            OR d.title ILIKE ('%' || $1 || '%') \
                            OR d.title % $1) \
                     ORDER BY score DESC, dc.chunk_index LIMIT $4",
                )
                .bind(keyword)
                .bind(filter.include_unpublished)
                .bind(&categories)
                .bind(filter.limit)
                .bind(&windows)
                .fetch_all(pool)
                .await
            }
        };

        let rows = rows.map_err(map_db_error)?;
        Ok(rows.into_iter().map(RetrievalHitRow::into_hit).collect())
    }

    async fn count_embedded_chunks(&self) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM document_chunks \
             WHERE superseded_at IS NULL AND embedding IS NOT NULL",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)
    }

    async fn list_chunks_missing_embedding(&self, limit: i64) -> RepoResult<Vec<PendingEmbedding>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (Uuid, String)>(
            "SELECT id, content FROM document_chunks \
             WHERE superseded_at IS NULL AND embedding IS NULL \
             ORDER BY created_at, chunk_index LIMIT $1",
        )
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(chunk_id, content)| PendingEmbedding { chunk_id, content })
            .collect())
    }

    async fn list_chunks_missing_embedding_in_document(
        &self,
        document_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<PendingEmbedding>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (Uuid, String)>(
            "SELECT id, content FROM document_chunks \
             WHERE document_id = $1 AND superseded_at IS NULL AND embedding IS NULL \
             ORDER BY chunk_index LIMIT $2",
        )
        .bind(document_id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(chunk_id, content)| PendingEmbedding { chunk_id, content })
            .collect())
    }

    async fn set_chunk_embedding(
        &self,
        chunk_id: Uuid,
        embedding: &[f32],
        model: &str,
        dimensions: i32,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 条件里保留 `superseded_at IS NULL`：回填期间若该片段恰好被新一轮入库软失效，
        // 就不该再给它写向量（否则会留下「已失效但带向量」的脏行）。
        sqlx::query(
            "UPDATE document_chunks \
             SET embedding = $2, embedding_model = $3, embedding_dimensions = $4 \
             WHERE id = $1 AND superseded_at IS NULL",
        )
        .bind(chunk_id)
        .bind(Vector::from(embedding.to_vec()))
        .bind(model)
        .bind(dimensions)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }
}

/// 插入入库任务：`idempotency_key` 保证同一文档同时只有一个进行中任务。
async fn insert_ingest_task(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    document_id: Uuid,
    max_attempts: i32,
) -> RepoResult<Uuid> {
    let payload = serde_json::json!({
        "document_id": document_id.to_string(),
        "max_attempts": max_attempts,
    });

    sqlx::query_scalar(
        "INSERT INTO tasks (type, payload, status, idempotency_key) \
         VALUES ('knowledge_ingest', $1, 'pending', 'ingest:' || $2) RETURNING id",
    )
    .bind(payload)
    .bind(document_id.to_string())
    .fetch_one(&mut **tx)
    .await
    .map_err(|err| {
        if is_unique_violation(&err) {
            RepoError::Conflict
        } else {
            map_db_error(err)
        }
    })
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

#[derive(sqlx::FromRow)]
struct RetrievalHitRow {
    chunk_id: Uuid,
    document_id: Uuid,
    document_title: String,
    category: String,
    source_type: String,
    heading_path: Option<String>,
    excerpt: String,
    score: f32,
}

impl RetrievalHitRow {
    fn into_hit(self) -> RetrievalHit {
        RetrievalHit {
            chunk_id: self.chunk_id,
            document_id: self.document_id,
            document_title: self.document_title,
            category: self.category,
            source_type: self.source_type,
            heading_path: self.heading_path,
            excerpt: self.excerpt,
            score: self.score,
        }
    }
}

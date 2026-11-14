//! 知识库用例编排：上传、列表、详情、片段、重处理、发布、归档。
//!
//! 分层约束：业务规则委托 `domain::knowledge`；本层只做授权/范围隔离、取数、事务结果映射，
//! 不依赖 `sqlx`/`reqwest`/`axum`，也不返回 SQLx 实体。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{Datelike, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::knowledge::{
    ChunkConfig, DocumentFields, DocumentFilter, DocumentRecord, DocumentStats, DocumentStatus,
    FileCheckError, JobRecord, JobStatus, KnowledgeRuleError, PROCESSING_DIMENSIONS,
    ProcessingStatus, PublishStatus, RetrievalHit, RetrievalMode, RetrievalOutcome, RetrievalQuery,
    can_archive, can_publish, can_reprocess, detect_article_no, display_status, inspect_file,
    is_knowledge_admin, normalize_category, validate_document_fields,
};
use crate::domain::ports::{
    AuditEntry, AuditRepo, CreatedDocument, DocumentHasher, DocumentMetadataUpdate,
    DocumentStorage, DocumentWithStats, EmbeddingProvider, KnowledgeRepo, NewDocument, Page,
    PageResult, RepoError, RetrievalFilter, StateOutcome, StorageError,
};
use crate::domain::user::CurrentUser;
use crate::error::{AppError, ErrorCode};

/// 向量回填结果（管理端一次性操作，不落任务表）。
pub struct BackfillOutcome {
    /// 本轮扫到的待补片段总数
    pub scanned: i64,
    /// 成功写入向量
    pub embedded: i64,
    /// 失败条数（维度不符 / 单条写库失败 / 上游中断的剩余部分）
    pub failed: i64,
    /// 仍缺向量的片段数（`> 0` 说明还有遗留，可再点一次）
    pub remaining: i64,
    pub model: String,
    pub dimensions: usize,
}

/// 上传输入（身份由用例从 `CurrentUser` 校验）。
pub struct UploadInput {
    pub title: String,
    /// 语料分类 slug（空串回落 `general`）。
    pub category: String,
    pub issuing_authority: String,
    pub document_no: Option<String>,
    pub version_label: Option<String>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub original_file_name: String,
    pub declared_mime: Option<String>,
    pub bytes: Vec<u8>,
}

/// 上传/重处理受理结果。
#[derive(Debug, Clone, Copy)]
pub struct UploadAccepted {
    pub document_id: Uuid,
    pub job_id: Uuid,
    pub job_status: JobStatus,
    pub document_status: DocumentStatus,
}

/// 列表项（文档 + 最新任务 + 有效片段数）。
#[derive(Debug, Clone)]
pub struct DocumentSummary {
    pub document: DocumentRecord,
    pub job: Option<JobRecord>,
    pub chunk_count: i64,
    pub char_count: i64,
    /// 已向量化片段数（0 且 chunk_count>0 表示待向量化）。
    pub embedded_count: i64,
}

/// 详情（文档 + 最新任务 + 有效片段数）。
#[derive(Debug, Clone)]
pub struct DocumentDetail {
    pub document: DocumentRecord,
    pub job: Option<JobRecord>,
    pub chunk_count: i64,
    pub char_count: i64,
    /// 已向量化片段数（0 且 chunk_count>0 表示待向量化）。
    pub embedded_count: i64,
}

/// 发布/归档后的状态视图。
#[derive(Debug, Clone, Copy)]
pub struct DocumentStatusView {
    pub id: Uuid,
    pub status: DocumentStatus,
    pub published_at: Option<chrono::DateTime<Utc>>,
    pub archived_at: Option<chrono::DateTime<Utc>>,
}

pub struct KnowledgeService {
    documents: Arc<dyn KnowledgeRepo>,
    storage: Arc<dyn DocumentStorage>,
    audit: Arc<dyn AuditRepo>,
    hasher: Arc<dyn DocumentHasher>,
    /// 检索用：配置了 Embedding 才走向量，否则关键词兜底。
    embedding: Arc<dyn EmbeddingProvider>,
    max_attempts: i32,
    max_document_bytes: u64,
    /// 向量检索的相关性门槛（余弦相似度）；`0.0` 表示不过滤。
    min_score: f32,
}

impl KnowledgeService {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        documents: Arc<dyn KnowledgeRepo>,
        storage: Arc<dyn DocumentStorage>,
        audit: Arc<dyn AuditRepo>,
        hasher: Arc<dyn DocumentHasher>,
        embedding: Arc<dyn EmbeddingProvider>,
        max_attempts: i32,
        max_document_bytes: u64,
        min_score: f32,
    ) -> Self {
        Self {
            documents,
            storage,
            audit,
            hasher,
            embedding,
            max_attempts,
            max_document_bytes,
            min_score: min_score.clamp(0.0, 1.0),
        }
    }

    pub async fn upload(
        &self,
        input: UploadInput,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<UploadAccepted, AppError> {
        require_admin(actor)?;

        let category = normalize_category(&input.category).map_err(map_field_error)?;

        let fields = DocumentFields {
            title: input.title.clone(),
            issuing_authority: input.issuing_authority.clone(),
            document_no: input.document_no.clone(),
            version_label: input.version_label.clone(),
            effective_from: input.effective_from,
            effective_to: input.effective_to,
        };
        validate_document_fields(&fields).map_err(map_field_error)?;

        if input.original_file_name.chars().count() > 255 {
            return Err(AppError::validation("文件名不得超过 255 字符"));
        }

        let extension = input
            .original_file_name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let head_len = input.bytes.len().min(1024);
        let kind = inspect_file(
            &extension,
            input.declared_mime.as_deref(),
            &input.bytes[..head_len],
            input.bytes.len() as u64,
            self.max_document_bytes,
        )
        .map_err(map_file_error)?;

        let now = Utc::now();
        let storage_key = format!(
            "documents/{}/{:02}/{}.{}",
            now.year(),
            now.month(),
            Uuid::new_v4(),
            kind.ext()
        );
        let file_hash = self.hasher.sha256_hex(&input.bytes);

        self.storage
            .put(&storage_key, &input.bytes)
            .await
            .map_err(map_storage_error)?;

        let command = NewDocument {
            article_id: None,
            title: input.title.trim().to_string(),
            category,
            document_no: input.document_no.map(|value| value.trim().to_string()),
            issuing_authority: input.issuing_authority.trim().to_string(),
            version_label: input.version_label.map(|value| value.trim().to_string()),
            original_file_name: input.original_file_name,
            storage_key: storage_key.clone(),
            file_hash,
            mime_type: kind.mime().to_string(),
            file_ext: kind.ext().to_string(),
            size_bytes: input.bytes.len() as i64,
            effective_from: input.effective_from,
            effective_to: input.effective_to,
            uploaded_by: actor.user_id,
        };

        let CreatedDocument {
            document_id,
            job_id,
        } = match self
            .documents
            .create_with_job(&command, self.max_attempts)
            .await
        {
            Ok(value) => value,
            Err(err) => {
                let _ = self.storage.delete(&storage_key).await;
                return Err(match err {
                    RepoError::Conflict => {
                        AppError::coded(ErrorCode::DocumentDuplicate, "相同文件内容与版本已存在")
                    }
                    other => map_repo_error(other),
                });
            }
        };

        self.record_audit(
            actor,
            "document.upload",
            document_id,
            request_id,
            Some(format!("{{\"job_id\":\"{job_id}\"}}")),
        )
        .await;

        Ok(UploadAccepted {
            document_id,
            job_id,
            job_status: JobStatus::Queued,
            document_status: DocumentStatus::Uploaded,
        })
    }

    pub async fn list(
        &self,
        filter: DocumentFilter,
        actor: &CurrentUser,
        page: Page,
    ) -> Result<PageResult<DocumentSummary>, AppError> {
        require_admin(actor)?;

        let page_result = self
            .documents
            .list_documents(&filter, page)
            .await
            .map_err(map_repo_error)?;

        let mut items = Vec::with_capacity(page_result.items.len());
        for DocumentWithStats {
            document,
            chunk_count,
            char_count,
            embedded_count,
        } in page_result.items
        {
            let job = self
                .documents
                .latest_job(document.id)
                .await
                .map_err(map_repo_error)?;
            items.push(DocumentSummary {
                document,
                job,
                chunk_count,
                char_count,
                embedded_count,
            });
        }

        Ok(PageResult {
            items,
            total: page_result.total,
        })
    }

    pub async fn detail(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<DocumentDetail, AppError> {
        let document = self.visible_document(document_id, actor).await?;
        let job = self
            .documents
            .latest_job(document.id)
            .await
            .map_err(map_repo_error)?;
        let chunks = self
            .documents
            .list_chunks(document.id)
            .await
            .map_err(map_repo_error)?;
        let chunk_count = chunks.len() as i64;
        let char_count = chunks
            .iter()
            .map(|chunk| chunk.content.chars().count() as i64)
            .sum();
        let embedded_count = chunks
            .iter()
            .filter(|chunk| chunk.embedding_model.is_some())
            .count() as i64;
        Ok(DocumentDetail {
            document,
            job,
            chunk_count,
            char_count,
            embedded_count,
        })
    }

    pub async fn list_chunks(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<Vec<crate::domain::knowledge::ChunkRecord>, AppError> {
        let document = self.visible_document(document_id, actor).await?;
        self.documents
            .list_chunks(document.id)
            .await
            .map_err(map_repo_error)
    }

    pub async fn reprocess(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<UploadAccepted, AppError> {
        let document = self.visible_document(document_id, actor).await?;
        let job = self
            .documents
            .latest_job(document.id)
            .await
            .map_err(map_repo_error)?;
        let has_active_job = job
            .as_ref()
            .map(|value| matches!(value.status, JobStatus::Queued | JobStatus::Processing))
            .unwrap_or(false);

        can_reprocess(
            document.processing_status,
            document.publish_status,
            has_active_job,
        )
        .map_err(map_rule_error)?;

        let job_id = self
            .documents
            .create_reprocess_job(document.id, self.max_attempts)
            .await
            .map_err(|err| match err {
                RepoError::Conflict => {
                    AppError::coded(ErrorCode::IngestionJobBusy, "文档已有进行中的入库任务")
                }
                other => map_repo_error(other),
            })?;

        self.record_audit(
            actor,
            "document.reprocess",
            document.id,
            request_id,
            Some(format!("{{\"job_id\":\"{job_id}\"}}")),
        )
        .await;

        Ok(UploadAccepted {
            document_id: document.id,
            job_id,
            job_status: JobStatus::Queued,
            document_status: DocumentStatus::Uploaded,
        })
    }

    pub async fn publish(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<DocumentStatusView, AppError> {
        let document = self.visible_document(document_id, actor).await?;
        let chunk_count = self
            .documents
            .count_active_chunks(document.id)
            .await
            .map_err(map_repo_error)?;
        can_publish(document.processing_status, chunk_count).map_err(map_rule_error)?;

        let outcome = self
            .documents
            .apply_publish(document.id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        match outcome {
            StateOutcome::Applied | StateOutcome::AlreadyInState => {}
            StateOutcome::Conflict => {
                return Err(AppError::coded(
                    ErrorCode::InvalidStateTransition,
                    "文档状态已变更，请刷新后重试",
                ));
            }
            StateOutcome::NotFound => return Err(AppError::not_found("文档不存在")),
        }

        let latest = self
            .documents
            .find_by_id(document.id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("文档不存在"))?;

        // 归档后重新上线记独立审计事件，便于区分首次发布与恢复发布。
        let audit_action = if document.publish_status == PublishStatus::Archived {
            "document.restore"
        } else {
            "document.publish"
        };
        self.record_audit(actor, audit_action, document.id, request_id, None)
            .await;

        Ok(DocumentStatusView {
            id: latest.id,
            status: latest.display_status(),
            published_at: latest.published_at,
            archived_at: latest.archived_at,
        })
    }

    pub async fn archive(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<DocumentStatusView, AppError> {
        let document = self.visible_document(document_id, actor).await?;
        can_archive(document.publish_status).map_err(map_rule_error)?;

        let outcome = self
            .documents
            .apply_archive(document.id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        match outcome {
            StateOutcome::Applied | StateOutcome::AlreadyInState => {}
            StateOutcome::Conflict => {
                return Err(AppError::coded(
                    ErrorCode::InvalidStateTransition,
                    "文档状态已变更，请刷新后重试",
                ));
            }
            StateOutcome::NotFound => return Err(AppError::not_found("文档不存在")),
        }

        let latest = self
            .documents
            .find_by_id(document.id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("文档不存在"))?;

        self.record_audit(actor, "document.archive", document.id, request_id, None)
            .await;

        Ok(DocumentStatusView {
            id: latest.id,
            status: latest.display_status(),
            published_at: latest.published_at,
            archived_at: latest.archived_at,
        })
    }

    /// 更新文档描述字段（文件本体与片段不变；改标题/分类不需重新入库）。
    #[allow(clippy::too_many_arguments)]
    pub async fn update_metadata(
        &self,
        document_id: Uuid,
        title: String,
        category: String,
        issuing_authority: String,
        document_no: Option<String>,
        version_label: Option<String>,
        effective_from: Option<NaiveDate>,
        effective_to: Option<NaiveDate>,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<DocumentRecord, AppError> {
        let document = self.visible_document(document_id, actor).await?;

        let category = normalize_category(&category).map_err(map_field_error)?;
        let fields = DocumentFields {
            title: title.clone(),
            issuing_authority: issuing_authority.clone(),
            document_no: document_no.clone(),
            version_label: version_label.clone(),
            effective_from,
            effective_to,
        };
        validate_document_fields(&fields).map_err(map_field_error)?;

        let command = DocumentMetadataUpdate {
            document_id: document.id,
            title: title.trim().to_string(),
            category,
            issuing_authority: issuing_authority.trim().to_string(),
            document_no: document_no.map(|value| value.trim().to_string()),
            version_label: version_label.map(|value| value.trim().to_string()),
            effective_from,
            effective_to,
        };

        let outcome = self
            .documents
            .update_metadata(&command)
            .await
            .map_err(|err| match err {
                RepoError::Conflict => {
                    AppError::coded(ErrorCode::DocumentDuplicate, "同一版本号已存在")
                }
                other => map_repo_error(other),
            })?;

        if outcome == StateOutcome::NotFound {
            return Err(AppError::not_found("文档不存在"));
        }

        self.record_audit(actor, "document.update", document.id, request_id, None)
            .await;

        self.documents
            .find_by_id(document.id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("文档不存在"))
    }

    /// 删除文档（物理删除片段与文件；已发布需先归档）。
    pub async fn delete(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<(), AppError> {
        let document = self.visible_document(document_id, actor).await?;

        if document.publish_status == PublishStatus::Published {
            return Err(AppError::coded(
                ErrorCode::InvalidStateTransition,
                "已发布文档须先归档再删除",
            ));
        }
        if document.processing_status == ProcessingStatus::Processing {
            return Err(AppError::coded(
                ErrorCode::IngestionJobBusy,
                "文档正在入库，请稍后再删除",
            ));
        }

        let deleted = self
            .documents
            .delete_document(document.id)
            .await
            .map_err(map_repo_error)?;
        if !deleted {
            return Err(AppError::not_found("文档不存在"));
        }

        // 文件本体删除失败不改变业务结果，仅记录告警（孤立文件可事后清理）。
        if let Err(err) = self.storage.delete(&document.storage_key).await {
            tracing::warn!(error = ?err, document_id = %document.id, "文档文件删除失败");
        }

        self.record_audit(actor, "document.delete", document.id, request_id, None)
            .await;

        Ok(())
    }

    /// 知识库看板统计。
    pub async fn stats(&self, actor: &CurrentUser) -> Result<DocumentStats, AppError> {
        require_admin(actor)?;
        self.documents.stats().await.map_err(map_repo_error)
    }

    /// 检索测试（管理端）：配置了 Embedding 走向量检索，否则关键词兜底。
    pub async fn search(
        &self,
        query: RetrievalQuery,
        actor: &CurrentUser,
    ) -> Result<RetrievalOutcome, AppError> {
        require_admin(actor)?;
        self.retrieve(query).await
    }

    /// 内网检索（AI 服务回调）：**不做角色校验**，调用方必须是 `/internal/tools/rag`
    /// 这条已用服务令牌鉴权的路由；只允许检索已发布语料，避免把草稿喂给模型。
    pub async fn search_internal(
        &self,
        query: RetrievalQuery,
    ) -> Result<RetrievalOutcome, AppError> {
        self.retrieve(RetrievalQuery {
            include_unpublished: false,
            ..query
        })
        .await
    }

    /// 回填向量（管理端）：只给「没有向量的活跃片段」补 `embedding` 三列，
    /// **不重新切分、不改文档状态**，因此可以对已发布语料安全执行。
    ///
    /// 为什么需要它：`POST /admin/documents/{id}/reprocess` 要求先归档已发布文档——
    /// 只是想把新配的 Embedding 模型作用到存量语料，不该让线上文档先下线。
    ///
    /// 幂等：跑完仍无向量的片段才留在结果里，重复调用不会重复计费。
    pub async fn backfill_embeddings(
        &self,
        actor: &CurrentUser,
    ) -> Result<BackfillOutcome, AppError> {
        require_admin(actor)?;

        let model = self.embedding.model_id().trim().to_string();
        if model.is_empty() {
            return Err(AppError::business_rule_violation(
                "未配置 Embedding 模型（AI_BASE_URL / AI_API_KEY / AI_EMBEDDING_MODEL），无法回填向量",
            ));
        }
        let dimensions = self.embedding.dimensions();
        if dimensions != PROCESSING_DIMENSIONS {
            return Err(AppError::business_rule_violation(format!(
                "Embedding 维度 {dimensions} 与向量列 {PROCESSING_DIMENSIONS} 不一致，请调整 AI_EMBEDDING_DIMENSIONS"
            )));
        }

        // 每轮取一批；`embed()` 内部还会按 `AI_EMBEDDING_BATCH_SIZE` 再分批。
        const ROUND: i64 = 32;
        // 硬上限：异常情况下（例如上游一直返回空向量）也不会无限循环。
        const MAX_ROUNDS: usize = 200;

        let mut scanned = 0i64;
        let mut embedded = 0i64;
        let mut failed = 0i64;

        for _ in 0..MAX_ROUNDS {
            let pending = self
                .documents
                .list_chunks_missing_embedding(ROUND)
                .await
                .map_err(map_repo_error)?;
            if pending.is_empty() {
                break;
            }
            scanned += pending.len() as i64;

            let texts: Vec<String> = pending.iter().map(|item| item.content.clone()).collect();
            let vectors = match self.embedding.embed(&texts).await {
                Ok(vectors) if vectors.len() == pending.len() => vectors,
                Ok(vectors) => {
                    tracing::warn!(
                        want = pending.len(),
                        got = vectors.len(),
                        "Embedding 返回条数与片段数不一致，终止回填"
                    );
                    failed += pending.len() as i64;
                    break;
                }
                Err(err) => {
                    // 上游故障（401/429/超时）不必继续打：直接停下，让调用方看到真实错误。
                    tracing::warn!(error = ?err, "Embedding 调用失败，终止回填");
                    failed += pending.len() as i64;
                    break;
                }
            };

            for (item, vector) in pending.iter().zip(vectors.iter()) {
                if vector.len() != dimensions {
                    failed += 1;
                    continue;
                }
                match self
                    .documents
                    .set_chunk_embedding(item.chunk_id, vector, &model, dimensions as i32)
                    .await
                {
                    Ok(()) => embedded += 1,
                    Err(err) => {
                        tracing::warn!(error = ?err, chunk = %item.chunk_id, "单条向量回填失败");
                        failed += 1;
                    }
                }
            }
        }

        // 剩余量：再查一次（上限 1000，超过则只是下界）；用于前端提示"是否还要再点一次"。
        let remaining = self
            .documents
            .list_chunks_missing_embedding(1000)
            .await
            .map_err(map_repo_error)?
            .len() as i64;

        Ok(BackfillOutcome {
            scanned,
            embedded,
            failed,
            remaining,
            model,
            dimensions,
        })
    }

    /// 单文档向量回填（「重新向量化」）：只给该文档缺失向量的活跃片段写 embedding，
    /// 不重切分、不改文档状态，已发布语料也可安全执行。
    ///
    /// 与全局回填的差异仅在于片段筛选范围限定在单个文档内；返回结构复用 BackfillOutcome，
    /// 其中 `remaining` 仍是全库剩余量（供前端提示是否继续）。
    pub async fn embed_document(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<BackfillOutcome, AppError> {
        require_admin(actor)?;

        let document = self.visible_document(document_id, actor).await?;
        let model = self.embedding.model_id().trim().to_string();
        if model.is_empty() {
            return Err(AppError::business_rule_violation(
                "未配置 Embedding 模型（AI_BASE_URL / AI_API_KEY / AI_EMBEDDING_MODEL），无法向量化",
            ));
        }
        let dimensions = self.embedding.dimensions();
        if dimensions != PROCESSING_DIMENSIONS {
            return Err(AppError::business_rule_violation(format!(
                "Embedding 维度 {dimensions} 与向量列 {PROCESSING_DIMENSIONS} 不一致，请调整 AI_EMBEDDING_DIMENSIONS"
            )));
        }

        const ROUND: i64 = 64;
        const MAX_ROUNDS: usize = 40;

        let mut scanned = 0i64;
        let mut embedded = 0i64;
        let mut failed = 0i64;

        for _ in 0..MAX_ROUNDS {
            let pending = self
                .documents
                .list_chunks_missing_embedding_in_document(document.id, ROUND)
                .await
                .map_err(map_repo_error)?;
            if pending.is_empty() {
                break;
            }
            scanned += pending.len() as i64;

            let texts: Vec<String> = pending.iter().map(|item| item.content.clone()).collect();
            let vectors = match self.embedding.embed(&texts).await {
                Ok(vectors) if vectors.len() == pending.len() => vectors,
                Ok(vectors) => {
                    tracing::warn!(
                        want = pending.len(),
                        got = vectors.len(),
                        "Embedding 返回条数与片段数不一致，终止回填"
                    );
                    failed += pending.len() as i64;
                    break;
                }
                Err(err) => {
                    tracing::warn!(error = ?err, document = %document.id, "Embedding 调用失败，终止回填");
                    failed += pending.len() as i64;
                    break;
                }
            };

            for (item, vector) in pending.iter().zip(vectors.iter()) {
                if vector.len() != dimensions {
                    failed += 1;
                    continue;
                }
                match self
                    .documents
                    .set_chunk_embedding(item.chunk_id, vector, &model, dimensions as i32)
                    .await
                {
                    Ok(()) => embedded += 1,
                    Err(err) => {
                        tracing::warn!(error = ?err, chunk = %item.chunk_id, "单条向量回填失败");
                        failed += 1;
                    }
                }
            }
        }

        let remaining = self
            .documents
            .list_chunks_missing_embedding(1000)
            .await
            .map_err(map_repo_error)?
            .len() as i64;

        Ok(BackfillOutcome {
            scanned,
            embedded,
            failed,
            remaining,
            model,
            dimensions,
        })
    }

    async fn retrieve(&self, query: RetrievalQuery) -> Result<RetrievalOutcome, AppError> {
        let text = query.text.trim().to_string();
        if text.is_empty() {
            return Err(AppError::validation("检索内容不能为空"));
        }

        let started = std::time::Instant::now();
        let limit = query.limit.clamp(1, 30) as i64;
        let vector_ready = self
            .documents
            .count_embedded_chunks()
            .await
            .map_err(map_repo_error)?
            > 0;

        let base = RetrievalFilter {
            query_vec: None,
            keyword: Some(text.clone()),
            keywords: keyword_windows(&text),
            categories: query.categories,
            include_unpublished: query.include_unpublished,
            // 两路各自多取一倍，给融合留出余量
            limit: limit * 2,
        };

        let query_vec = if vector_ready && !self.embedding.model_id().trim().is_empty() {
            // bge-m3 是「无需指令」的模型，加了中文指令前缀反而会拉低相似度；
            // 只有 bge-large-zh / small-zh 这类才需要 query instruction。
            let model = self.embedding.model_id().to_ascii_lowercase();
            let input = if model.contains("bge-m3") {
                text.clone()
            } else {
                format!("为这个句子生成表示以用于检索相关文章：{text}")
            };
            match self.embedding.embed(&[input]).await {
                Ok(mut vectors) if !vectors.is_empty() => vectors.pop(),
                Ok(_) => None,
                Err(err) => {
                    tracing::warn!(error = ?err, "查询向量化失败，降级为关键词检索");
                    None
                }
            }
        } else {
            None
        };

        // 配置了 Embedding 时**两路并行召回再融合**：纯向量会丢掉「熄灯」「三方协议」
        // 这类精确词命中（小语料下尤其明显），纯关键词又召不回同义表述。
        let (hits, mode) = match query_vec {
            Some(vector) => {
                let raw_vector_hits = self
                    .documents
                    .search_chunks(&RetrievalFilter {
                        query_vec: Some(vector),
                        ..base.clone()
                    })
                    .await
                    .map_err(map_repo_error)?;
                let keyword_hits = self
                    .documents
                    .search_chunks(&base)
                    .await
                    .map_err(map_repo_error)?;
                let (vector_hits, keyword_hits) =
                    gate_by_score(raw_vector_hits, keyword_hits, self.min_score);
                (
                    // 后面还要按文档去重，这里多留些余量，避免去重后不足 limit 条。
                    fuse_rrf(vector_hits, keyword_hits, limit as usize * 3),
                    RetrievalMode::Hybrid,
                )
            }
            None => (
                self.documents
                    .search_chunks(&base)
                    .await
                    .map_err(map_repo_error)?,
                RetrievalMode::Keyword,
            ),
        };

        // 同一文档只保留得分最高的片段，再裁到调用方要的条数：
        // 一篇长文档被切成多个 chunk 时会连着排进前几名，让「K 条来源」看起来只有一两篇资料。
        let hits = dedup_by_document(hits)
            .into_iter()
            .take(limit as usize)
            .collect();

        Ok(RetrievalOutcome {
            mode,
            hits,
            took_ms: started.elapsed().as_millis() as u64,
            vector_ready,
        })
    }

    async fn visible_document(
        &self,
        document_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<DocumentRecord, AppError> {
        require_admin(actor)?;
        let document = self
            .documents
            .find_by_id(document_id)
            .await
            .map_err(map_repo_error)?
            // 不可见与不存在统一 404，避免泄露资源存在性。
            .ok_or_else(|| AppError::not_found("文档不存在"))?;

        Ok(document)
    }

    async fn record_audit(
        &self,
        actor: &CurrentUser,
        action: &str,
        document_id: Uuid,
        request_id: Option<String>,
        metadata: Option<String>,
    ) {
        let entry = AuditEntry {
            actor_id: actor.user_id,
            action: action.to_string(),
            resource_type: "document".to_string(),
            resource_id: document_id,
            request_id,
            metadata,
        };
        if let Err(err) = self.audit.record(&entry).await {
            tracing::warn!(error = %repo_error_text(&err), action = action, "审计写入失败");
        }
    }
}

/// 切分纯函数入口（供 `IngestionService` 复用）。
pub fn chunk_blocks(
    blocks: &[crate::domain::knowledge::ParsedBlock],
    config: &ChunkConfig,
) -> Vec<crate::domain::knowledge::ChunkDraft> {
    crate::domain::knowledge::split_blocks(blocks, config)
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if is_knowledge_admin(actor) {
        Ok(())
    } else {
        Err(AppError::forbidden("需要知识库管理员权限"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "数据冲突"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

fn repo_error_text(err: &RepoError) -> &str {
    match err {
        RepoError::Unavailable => "unavailable",
        RepoError::Conflict => "conflict",
        RepoError::NotFound => "not_found",
        RepoError::Database(_) => "database",
    }
}

fn map_field_error(err: crate::domain::knowledge::KnowledgeFieldError) -> AppError {
    AppError::Validation {
        message: err.message(),
        details: Some(serde_json::json!({ "field": err.field })),
    }
}

fn map_file_error(err: FileCheckError) -> AppError {
    match err {
        FileCheckError::TooLarge => AppError::coded(ErrorCode::FileTooLarge, "文件超过大小上限"),
        FileCheckError::Empty => AppError::validation("文件为空"),
        FileCheckError::Unsupported | FileCheckError::Executable => {
            AppError::coded(ErrorCode::UnsupportedFileType, "不支持的文件类型")
        }
    }
}

fn map_storage_error(_err: StorageError) -> AppError {
    AppError::service_unavailable("文件存储不可用")
}

fn map_rule_error(err: KnowledgeRuleError) -> AppError {
    match err {
        KnowledgeRuleError::ProcessingNotSucceeded | KnowledgeRuleError::NoChunks => {
            AppError::coded(ErrorCode::BusinessRuleViolation, err.message())
        }
        KnowledgeRuleError::PublishStateNotPending
        | KnowledgeRuleError::NotPublished
        | KnowledgeRuleError::ReprocessWhilePublished => {
            AppError::coded(ErrorCode::InvalidStateTransition, err.message())
        }
        KnowledgeRuleError::JobBusy => AppError::coded(ErrorCode::IngestionJobBusy, err.message()),
    }
}

#[allow(dead_code)]
fn _unused_helpers(processing: ProcessingStatus) -> DocumentStatus {
    let _ = detect_article_no("");
    display_status(
        processing,
        crate::domain::knowledge::PublishStatus::PendingReview,
    )
}

/// 中文关键词滑窗：查询串按 4 字滑窗切成候选词。
///
/// 中文没有开箱可用的分词器，整句 `similarity` 对"把多个词拼成的问题"几乎必漏
/// （实测 similarity≈0.04）；按 4 字滑窗 + `word_similarity` 后，
/// 只要问题里的任意 4 字片段在语料中出现，就能召回（例如"实习报告成绩评定比例"
/// 中的"成绩评定"）。窗口数封顶 24，避免超长查询拖慢 SQL。
fn keyword_windows(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= 4 {
        return vec![text.to_string()];
    }
    let mut windows: Vec<String> = (0..=chars.len() - 4)
        .map(|start| chars[start..start + 4].iter().collect())
        .collect();
    windows.truncate(24);
    windows
}

/// 按相关性门槛过滤候选片段。
///
/// 只作用于向量那一路：`score` 此时是余弦相似度，量纲统一；关键词那一路是
/// `word_similarity`（另有 `> 0.5` 的召回守卫），两者不能共用同一个阈值。
///
/// 两路都被清空时保留向量最近的一条：宁可给模型一条勉强相关的资料，
/// 也不要让「本次没有检索到片段」变成常态——模型拿不到片段就只能空口作答。
fn gate_by_score(
    vector_hits: Vec<RetrievalHit>,
    keyword_hits: Vec<RetrievalHit>,
    min_score: f32,
) -> (Vec<RetrievalHit>, Vec<RetrievalHit>) {
    if min_score <= 0.0 {
        return (vector_hits, keyword_hits);
    }

    let kept: Vec<RetrievalHit> = vector_hits
        .iter()
        .filter(|hit| hit.score >= min_score)
        .cloned()
        .collect();
    if !kept.is_empty() || !keyword_hits.is_empty() {
        return (kept, keyword_hits);
    }

    match vector_hits.into_iter().next() {
        // 已按距离升序返回，第一条就是最接近的。
        Some(best) => (vec![best], keyword_hits),
        None => (Vec::new(), keyword_hits),
    }
}

/// 同一文档只保留排名最靠前（得分最高）的片段。
///
/// 输入需已按相关性排序；`document_id` 首次出现的那条胜出。
fn dedup_by_document(hits: Vec<RetrievalHit>) -> Vec<RetrievalHit> {
    let mut seen: HashSet<Uuid> = HashSet::with_capacity(hits.len());
    let mut out = Vec::with_capacity(hits.len());
    for hit in hits {
        if seen.insert(hit.document_id) {
            out.push(hit);
        }
    }
    out
}

/// RRF（Reciprocal Rank Fusion）融合两路召回结果。
///
/// 只用**排名**不用原始分：向量余弦与 trigram 相似度不同量纲，直接加权相加没有意义；
/// 排名融合不需要调阈值，也不会因为某一路整体分数偏高而压死另一路。
/// 同一条片段被两路同时命中时分数相加，自然排到前面。
///
/// 返回的 `score` 仍是**来源侧的原始分**（相似度 / trigram），便于排查；
/// 因此 `mode = hybrid` 时列表顺序按 RRF，`score` 不保证单调递减。
fn fuse_rrf(
    vector_hits: Vec<RetrievalHit>,
    keyword_hits: Vec<RetrievalHit>,
    limit: usize,
) -> Vec<RetrievalHit> {
    /// RRF 的平滑常数，取论文默认值：越大越弱化头部差距。
    const RRF_K: f32 = 60.0;

    let mut scores: HashMap<Uuid, f32> = HashMap::new();
    let mut by_id: HashMap<Uuid, RetrievalHit> = HashMap::new();

    for (rank, hit) in vector_hits.iter().enumerate() {
        *scores.entry(hit.chunk_id).or_insert(0.0) += 1.0 / (RRF_K + rank as f32 + 1.0);
        by_id.entry(hit.chunk_id).or_insert_with(|| hit.clone());
    }
    for (rank, hit) in keyword_hits.into_iter().enumerate() {
        *scores.entry(hit.chunk_id).or_insert(0.0) += 1.0 / (RRF_K + rank as f32 + 1.0);
        match by_id.get(&hit.chunk_id) {
            // 两路都有时保留原始分更高的那条，展示更贴近直觉
            Some(existing) if existing.score >= hit.score => {}
            _ => {
                by_id.insert(hit.chunk_id, hit);
            }
        }
    }

    let mut ranked: Vec<(Uuid, f32)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked
        .into_iter()
        .take(limit)
        .filter_map(|(chunk_id, _)| by_id.remove(&chunk_id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: u128, score: f32) -> RetrievalHit {
        RetrievalHit {
            chunk_id: Uuid::from_u128(id),
            document_id: Uuid::from_u128(1),
            document_title: format!("doc-{id}"),
            category: "general".to_string(),
            source_type: "upload".to_string(),
            heading_path: None,
            excerpt: "x".to_string(),
            score,
        }
    }

    #[test]
    fn rrf_puts_two_way_hit_first() {
        // 1 号两路都命中（排名各第 2），2 号只在向量里第 1，3 号只在关键词里第 1。
        let vector = vec![hit(2, 0.62), hit(1, 0.41)];
        let keyword = vec![hit(3, 0.55), hit(1, 0.13)];
        let fused = fuse_rrf(vector, keyword, 3);
        assert_eq!(fused.len(), 3, "三条都应保留");
        assert_eq!(
            fused[0].chunk_id,
            Uuid::from_u128(1),
            "两路共同命中应排第一"
        );
    }

    #[test]
    fn rrf_deduplicates_and_respects_limit() {
        let vector = vec![hit(7, 0.9), hit(8, 0.8)];
        let keyword = vec![hit(7, 0.3)];
        let fused = fuse_rrf(vector, keyword, 1);
        assert_eq!(fused.len(), 1);
        assert_eq!(fused[0].chunk_id, Uuid::from_u128(7));
        // 两路都有时保留原始分更高的那条（0.9 来自向量侧）
        assert!((fused[0].score - 0.9).abs() < f32::EPSILON);
    }

    #[test]
    fn rrf_handles_empty_lists() {
        assert!(fuse_rrf(Vec::new(), Vec::new(), 5).is_empty());
        let only_keyword = fuse_rrf(Vec::new(), vec![hit(9, 0.2)], 5);
        assert_eq!(only_keyword.len(), 1);
    }

    fn hit_of(document: u128, chunk: u128, score: f32) -> RetrievalHit {
        RetrievalHit {
            document_id: Uuid::from_u128(document),
            ..hit(chunk, score)
        }
    }

    #[test]
    fn gate_drops_hits_below_threshold() {
        let vector = vec![hit(1, 0.52), hit(2, 0.47), hit(3, 0.44), hit(4, 0.31)];
        let (kept, keyword) = gate_by_score(vector, Vec::new(), 0.45);
        let ids: Vec<Uuid> = kept.iter().map(|h| h.chunk_id).collect();
        assert_eq!(
            ids,
            vec![Uuid::from_u128(1), Uuid::from_u128(2)],
            "0.45 以下的候选应被丢弃，条数不再被凑满"
        );
        assert!(keyword.is_empty());
    }

    #[test]
    fn gate_keeps_one_fallback_when_nothing_clears_threshold() {
        let vector = vec![hit(1, 0.30), hit(2, 0.20)];
        let (kept, _) = gate_by_score(vector, Vec::new(), 0.45);
        assert_eq!(kept.len(), 1, "全被筛掉时保留最近一条兜底");
        assert_eq!(kept[0].chunk_id, Uuid::from_u128(1));
    }

    #[test]
    fn gate_does_not_touch_keyword_hits() {
        // 关键词那一路是 word_similarity，量纲不同，不能套用余弦阈值。
        let keyword = vec![hit(9, 0.12)];
        let (vector, keyword) = gate_by_score(vec![hit(1, 0.30)], keyword, 0.45);
        assert!(vector.is_empty());
        assert_eq!(keyword.len(), 1, "关键词命中不应被余弦阈值清掉");
    }

    #[test]
    fn gate_is_noop_when_threshold_disabled() {
        let vector = vec![hit(1, 0.10)];
        let (kept, _) = gate_by_score(vector, Vec::new(), 0.0);
        assert_eq!(kept.len(), 1);
    }

    #[test]
    fn dedup_keeps_best_chunk_per_document() {
        let hits = vec![
            hit_of(10, 1, 0.61),
            hit_of(10, 2, 0.58),
            hit_of(11, 3, 0.55),
            hit_of(10, 4, 0.52),
            hit_of(12, 5, 0.50),
        ];
        let deduped = dedup_by_document(hits);
        let docs: Vec<Uuid> = deduped.iter().map(|h| h.document_id).collect();
        assert_eq!(deduped.len(), 3, "同一文档只留一条");
        assert_eq!(
            docs,
            vec![
                Uuid::from_u128(10),
                Uuid::from_u128(11),
                Uuid::from_u128(12)
            ]
        );
        // 保留的是该文档排名最靠前（分数最高）的片段
        assert_eq!(deduped[0].chunk_id, Uuid::from_u128(1));
    }
}

//! 单任务入库编排：解析 → 切分 → Embedding（事务外）→ 事务内写入片段与成功状态。
//!
//! 约束：外部模型调用绝不在数据库事务内；任一步失败都落库为受控 `error_code`，
//! 不写堆栈、路径、密钥或正文；可重试错误由任务级 `attempts` 控制。

use std::sync::Arc;

use crate::application::knowledge::chunk_blocks;
use crate::domain::knowledge::PROCESSING_DIMENSIONS;
use crate::domain::knowledge::{ChunkConfig, DetectedFileType, JobRecord, JobStage, PublishStatus};
use crate::domain::ports::{
    DocumentParser, DocumentStorage, EmbeddingProvider, IngestionJobRepo, KnowledgeRepo, NewChunk,
    ParseError, ProviderError, RepoError, StorageError, SucceededIngestion,
};
use crate::error::AppError;

/// 单次执行失败分类。
#[derive(Debug, Clone)]
struct IngestionFailure {
    code: &'static str,
    message: String,
    retryable: bool,
}

impl IngestionFailure {
    fn new(code: &'static str, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
        }
    }
}

pub struct IngestionService {
    documents: Arc<dyn KnowledgeRepo>,
    jobs: Arc<dyn IngestionJobRepo>,
    storage: Arc<dyn DocumentStorage>,
    parser: Arc<dyn DocumentParser>,
    embedding: Arc<dyn EmbeddingProvider>,
    chunk_config: ChunkConfig,
}

impl IngestionService {
    pub fn new(
        documents: Arc<dyn KnowledgeRepo>,
        jobs: Arc<dyn IngestionJobRepo>,
        storage: Arc<dyn DocumentStorage>,
        parser: Arc<dyn DocumentParser>,
        embedding: Arc<dyn EmbeddingProvider>,
        chunk_config: ChunkConfig,
    ) -> Self {
        Self {
            documents,
            jobs,
            storage,
            parser,
            embedding,
            chunk_config,
        }
    }

    /// 领取一个到期任务（仓储内部 `FOR UPDATE SKIP LOCKED`）。
    pub async fn claim_next(&self) -> Result<Option<JobRecord>, AppError> {
        self.jobs.claim_next().await.map_err(map_repo_error)
    }

    /// 回收心跳过期任务。
    pub async fn reclaim_stale(&self, stale_seconds: u64) -> Result<usize, AppError> {
        self.jobs
            .reclaim_stale(stale_seconds)
            .await
            .map_err(map_repo_error)
    }

    /// 执行任务；失败时写库并返回 `Ok(())`（任务失败不等于进程失败）。
    pub async fn process_job(&self, job: JobRecord) -> Result<(), AppError> {
        match self.execute(&job).await {
            Ok(()) => Ok(()),
            Err(failure) => {
                tracing::warn!(
                    job_id = %job.id,
                    document_id = %job.document_id,
                    error_code = failure.code,
                    retryable = failure.retryable,
                    "入库任务失败"
                );
                self.jobs
                    .mark_failed(
                        job.id,
                        job.document_id,
                        failure.code,
                        &failure.message,
                        failure.retryable,
                    )
                    .await
                    .map_err(map_repo_error)
            }
        }
    }

    async fn execute(&self, job: &JobRecord) -> Result<(), IngestionFailure> {
        let document = self
            .documents
            .find_by_id(job.document_id)
            .await
            .map_err(repo_failure)?
            .ok_or_else(|| IngestionFailure::new("INTERNAL_ERROR", "文档不存在", false))?;

        // 未配置 Embedding 时降级为"只切分不向量化"：语料可检索（关键词模式），
        // 配置好模型后点"重新入库"即可补齐向量。
        let embedding_ready = !self.embedding.model_id().trim().is_empty();
        let dimensions = self.embedding.dimensions();
        if embedding_ready && dimensions != PROCESSING_DIMENSIONS {
            return Err(IngestionFailure::new(
                "EMBEDDING_DIMENSION_MISMATCH",
                "Embedding 维度与向量列维度不一致",
                false,
            ));
        }

        self.stage(job, JobStage::Parsing).await?;
        let bytes = self
            .storage
            .read(&document.storage_key)
            .await
            .map_err(storage_failure)?;

        let kind = DetectedFileType::from_extension(&document.file_ext).ok_or_else(|| {
            IngestionFailure::new("UNSUPPORTED_FILE_TYPE", "不支持的文件类型", false)
        })?;
        let parsed = self
            .parser
            .parse(&bytes, kind)
            .await
            .map_err(parse_failure)?;

        self.stage(job, JobStage::Chunking).await?;
        let drafts = chunk_blocks(&parsed.blocks, &self.chunk_config);
        if drafts.is_empty() {
            return Err(IngestionFailure::new(
                "DOCUMENT_PARSE_FAILED",
                "文档没有可切分内容",
                false,
            ));
        }
        self.heartbeat(job).await?;

        let chunks = if embedding_ready {
            self.stage(job, JobStage::Embedding).await?;
            let texts: Vec<String> = drafts.iter().map(|draft| draft.content.clone()).collect();
            let vectors = self
                .embedding
                .embed(&texts)
                .await
                .map_err(provider_failure)?;
            if vectors.len() != drafts.len() {
                return Err(IngestionFailure::new(
                    "MODEL_PROVIDER_ERROR",
                    "Embedding 返回条数与片段数不一致",
                    false,
                ));
            }

            let mut chunks = Vec::with_capacity(drafts.len());
            for (draft, vector) in drafts.into_iter().zip(vectors) {
                if vector.len() != dimensions {
                    return Err(IngestionFailure::new(
                        "EMBEDDING_DIMENSION_MISMATCH",
                        "Embedding 返回维度与配置不一致",
                        false,
                    ));
                }
                chunks.push(NewChunk {
                    chunk_index: draft.chunk_index,
                    content: draft.content,
                    heading_path: draft.heading_path,
                    article_no: draft.article_no,
                    page_no: draft.page_no,
                    embedding: Some(vector),
                    embedding_model: Some(self.embedding.model_id().to_string()),
                    embedding_dimensions: Some(dimensions as i32),
                });
            }
            chunks
        } else {
            tracing::info!(
                job_id = %job.id,
                document_id = %document.id,
                chunks = drafts.len(),
                "未配置 Embedding 模型，本次仅切分入库（检索走关键词兜底）"
            );
            drafts
                .into_iter()
                .map(|draft| NewChunk {
                    chunk_index: draft.chunk_index,
                    content: draft.content,
                    heading_path: draft.heading_path,
                    article_no: draft.article_no,
                    page_no: draft.page_no,
                    embedding: None,
                    embedding_model: None,
                    embedding_dimensions: None,
                })
                .collect()
        };

        self.stage(job, JobStage::Finalizing).await?;
        self.jobs
            .mark_succeeded(&SucceededIngestion {
                job_id: job.id,
                document_id: document.id,
                document_version: document.version_label.clone(),
                chunks,
            })
            .await
            .map_err(repo_failure)?;

        // 文章同步语料：入库成功即自动发布，学生端文章与智能体知识库保持同频可见。
        // 失败只记日志，不影响任务成功状态（管理员可在知识库页手动发布）。
        if document.source_type == "article"
            && document.publish_status == PublishStatus::PendingReview
        {
            match self
                .documents
                .apply_publish(document.id, document.uploaded_by)
                .await
            {
                Ok(_) => tracing::info!(document_id = %document.id, "文章语料已自动发布"),
                Err(err) => {
                    tracing::warn!(document_id = %document.id, error = ?err, "文章语料自动发布失败")
                }
            }
        }
        Ok(())
    }

    async fn stage(&self, job: &JobRecord, stage: JobStage) -> Result<(), IngestionFailure> {
        self.jobs
            .advance_stage(job.id, stage)
            .await
            .map_err(repo_failure)?;
        self.heartbeat(job).await
    }

    async fn heartbeat(&self, job: &JobRecord) -> Result<(), IngestionFailure> {
        self.jobs.heartbeat(job.id).await.map_err(repo_failure)
    }
}

fn repo_failure(err: RepoError) -> IngestionFailure {
    match err {
        RepoError::Unavailable => {
            IngestionFailure::new("STORAGE_UNAVAILABLE", "数据库暂不可用，稍后重试", true)
        }
        RepoError::Conflict => IngestionFailure::new("INTERNAL_ERROR", "入库任务数据冲突", false),
        RepoError::NotFound => IngestionFailure::new("NOT_FOUND", "资源不存在", false),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "ingestion database error");
            IngestionFailure::new("INTERNAL_ERROR", "服务内部错误", true)
        }
    }
}

fn storage_failure(_err: StorageError) -> IngestionFailure {
    IngestionFailure::new("STORAGE_UNAVAILABLE", "文档文件不可读", true)
}

fn parse_failure(err: ParseError) -> IngestionFailure {
    match err {
        ParseError::Unsupported => {
            IngestionFailure::new("UNSUPPORTED_FILE_TYPE", "不支持的文件类型", false)
        }
        ParseError::Corrupt | ParseError::Empty => {
            IngestionFailure::new("DOCUMENT_PARSE_FAILED", "文档解析失败", false)
        }
    }
}

fn provider_failure(err: ProviderError) -> IngestionFailure {
    match err {
        ProviderError::NotConfigured => {
            IngestionFailure::new("MODEL_NOT_CONFIGURED", "未配置模型服务", false)
        }
        ProviderError::Unauthorized => {
            IngestionFailure::new("MODEL_PROVIDER_ERROR", "模型服务鉴权失败", false)
        }
        ProviderError::RateLimited => IngestionFailure::new("RATE_LIMITED", "模型服务限流", true),
        ProviderError::Timeout => IngestionFailure::new("UPSTREAM_TIMEOUT", "模型服务超时", true),
        ProviderError::Upstream => {
            IngestionFailure::new("MODEL_PROVIDER_ERROR", "模型服务异常", true)
        }
        ProviderError::InvalidResponse => {
            IngestionFailure::new("MODEL_PROVIDER_ERROR", "模型响应不合法", false)
        }
        ProviderError::DimensionMismatch => IngestionFailure::new(
            "EMBEDDING_DIMENSION_MISMATCH",
            "Embedding 维度与配置不一致",
            false,
        ),
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::coded(crate::error::ErrorCode::Conflict, "数据冲突"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

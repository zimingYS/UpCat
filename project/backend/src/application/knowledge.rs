//! 知识库用例编排：上传、列表、详情、片段、重处理、发布、归档。
//!
//! 分层约束：业务规则委托 `domain::knowledge`；本层只做授权/范围隔离、取数、事务结果映射，
//! 不依赖 `sqlx`/`reqwest`/`axum`，也不返回 SQLx 实体。

use std::sync::Arc;

use chrono::{Datelike, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::knowledge::{
    ChunkConfig, DocumentFields, DocumentFilter, DocumentRecord, DocumentScope, DocumentStatus,
    FileCheckError, JobRecord, JobStatus, KnowledgeRuleError, ProcessingStatus, can_archive,
    can_manage_document_scope, can_publish, can_reprocess, detect_article_no, display_status,
    inspect_file, is_knowledge_admin, validate_document_fields,
};
use crate::domain::ports::{
    AuditEntry, AuditRepo, CreatedDocument, DocumentHasher, DocumentStorage, KnowledgeRepo,
    NewDocument, Page, PageResult, RepoError, StateOutcome, StorageError,
};
use crate::domain::user::{CurrentUser, Role};
use crate::error::{AppError, ErrorCode};

/// 上传输入（身份与学校范围由用例从 `CurrentUser`/授权校验决定）。
pub struct UploadInput {
    pub school_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub title: String,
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
}

/// 详情（文档 + 最新任务 + 有效片段数）。
#[derive(Debug, Clone)]
pub struct DocumentDetail {
    pub document: DocumentRecord,
    pub job: Option<JobRecord>,
    pub chunk_count: i64,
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
    max_attempts: i32,
    max_document_bytes: u64,
}

impl KnowledgeService {
    pub fn new(
        documents: Arc<dyn KnowledgeRepo>,
        storage: Arc<dyn DocumentStorage>,
        audit: Arc<dyn AuditRepo>,
        hasher: Arc<dyn DocumentHasher>,
        max_attempts: i32,
        max_document_bytes: u64,
    ) -> Self {
        Self {
            documents,
            storage,
            audit,
            hasher,
            max_attempts,
            max_document_bytes,
        }
    }

    pub async fn upload(
        &self,
        input: UploadInput,
        actor: &CurrentUser,
        request_id: Option<String>,
    ) -> Result<UploadAccepted, AppError> {
        require_admin(actor)?;
        if !can_manage_document_scope(actor, input.school_id, input.campus_id) {
            return Err(AppError::forbidden("无权在该学校/校区范围上传文档"));
        }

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
            school_id: input.school_id,
            campus_id: input.campus_id,
            title: input.title.trim().to_string(),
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
                    RepoError::Conflict => AppError::coded(
                        ErrorCode::DocumentDuplicate,
                        "同一学校、文件内容与版本已存在",
                    ),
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
        let scope = document_scope(actor);
        ensure_requested_scope(&scope, filter.school_id, filter.campus_id)?;

        let page_result = self
            .documents
            .list_by_scope(&scope, &filter, page)
            .await
            .map_err(map_repo_error)?;

        let mut items = Vec::with_capacity(page_result.items.len());
        for document in page_result.items {
            let job = self
                .documents
                .latest_job(document.id)
                .await
                .map_err(map_repo_error)?;
            let chunk_count = self
                .documents
                .count_active_chunks(document.id)
                .await
                .map_err(map_repo_error)?;
            items.push(DocumentSummary {
                document,
                job,
                chunk_count,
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
        let chunk_count = self
            .documents
            .count_active_chunks(document.id)
            .await
            .map_err(map_repo_error)?;
        Ok(DocumentDetail {
            document,
            job,
            chunk_count,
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

        self.record_audit(actor, "document.publish", document.id, request_id, None)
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

        if can_manage_document_scope(actor, document.school_id, document.campus_id) {
            Ok(document)
        } else {
            Err(AppError::not_found("文档不存在"))
        }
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

/// 授权范围推导：global → 不过滤；school → 按学校；campus → 仅该校区文档。
fn document_scope(actor: &CurrentUser) -> DocumentScope {
    let mut schools: Vec<Uuid> = Vec::new();
    let mut campuses: Vec<Uuid> = Vec::new();
    let mut global = false;

    for assignment in &actor.roles {
        match assignment.role {
            Role::SystemAdmin => global = true,
            Role::KnowledgeAdmin => match assignment.scope.scope_type.as_str() {
                "global" => global = true,
                "school" => {
                    if let Some(id) = assignment.scope.scope_id {
                        schools.push(id);
                    }
                }
                "campus" => {
                    if let Some(id) = assignment.scope.scope_id {
                        campuses.push(id);
                    }
                }
                _ => {}
            },
            Role::ServiceAdmin | Role::Student => {}
        }
    }

    if global {
        return DocumentScope {
            school_ids: None,
            campus_ids: None,
        };
    }

    schools.sort();
    schools.dedup();
    campuses.sort();
    campuses.dedup();

    if !schools.is_empty() {
        // 学校 scope 覆盖该校全部校区文档（含校级文档）。
        DocumentScope {
            school_ids: Some(schools),
            campus_ids: None,
        }
    } else {
        // 仅校区 scope：只可见该校区文档（校级文档 campus_id IS NULL 不可见）。
        DocumentScope {
            school_ids: None,
            campus_ids: Some(campuses),
        }
    }
}

fn ensure_requested_scope(
    scope: &DocumentScope,
    school_id: Option<Uuid>,
    campus_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let (Some(requested), Some(allowed)) = (school_id, scope.school_ids.as_ref())
        && !allowed.contains(&requested)
    {
        return Err(AppError::forbidden("无权查看该学校范围的文档"));
    }
    if let (Some(requested), Some(allowed)) = (campus_id, scope.campus_ids.as_ref())
        && !allowed.contains(&requested)
    {
        return Err(AppError::forbidden("无权查看该校区范围的文档"));
    }
    Ok(())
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

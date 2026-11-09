//! 知识库领域纯规则：状态、映射、任务状态机、字段校验、切分与文件类型判定。
//!
//! 约束：本模块不依赖 `sqlx`/`reqwest`/`axum`/`argon2`，仅使用 `uuid`/`chrono` 与标准库，
//! 便于单测并保持业务规则与基础设施解耦。

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

/// 向量列维度（与迁移 `vector(1024)`、D-05 暂定模型一致）。
pub const PROCESSING_DIMENSIONS: usize = 1024;

/// 未指定分类时的默认值（与迁移 `documents.category` 默认值一致）。
pub const DEFAULT_CATEGORY: &str = "general";

/// 分类 slug 规范化：去空白、转小写；空值回落默认分类。
///
/// 只允许 `a-z0-9-_`，长度 1..=32；不接受中文（中文属于展示名，放 i18n 映射）。
pub fn normalize_category(raw: &str) -> Result<String, KnowledgeFieldError> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return Ok(DEFAULT_CATEGORY.to_string());
    }
    if trimmed.chars().count() > 32 {
        return Err(KnowledgeFieldError::new("category", "不得超过 32 字符"));
    }
    if !trimmed
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err(KnowledgeFieldError::new(
            "category",
            "只允许字母、数字、连字符与下划线",
        ));
    }
    Ok(trimmed)
}

/// 文档处理状态（内部字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessingStatus {
    Uploaded,
    Processing,
    Succeeded,
    Failed,
}

#[allow(clippy::should_implement_trait)]
impl ProcessingStatus {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "uploaded" => Some(Self::Uploaded),
            "processing" => Some(Self::Processing),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Uploaded => "uploaded",
            Self::Processing => "processing",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }
}

/// 文档发布状态（内部字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishStatus {
    PendingReview,
    Published,
    Archived,
}

#[allow(clippy::should_implement_trait)]
impl PublishStatus {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "pending_review" => Some(Self::PendingReview),
            "published" => Some(Self::Published),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingReview => "pending_review",
            Self::Published => "published",
            Self::Archived => "archived",
        }
    }
}

/// 对外文档状态（契约六值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentStatus {
    Uploaded,
    Processing,
    PendingReview,
    Published,
    Failed,
    Archived,
}

#[allow(clippy::should_implement_trait)]
impl DocumentStatus {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "uploaded" => Some(Self::Uploaded),
            "processing" => Some(Self::Processing),
            "pending_review" => Some(Self::PendingReview),
            "published" => Some(Self::Published),
            "failed" => Some(Self::Failed),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Uploaded => "uploaded",
            Self::Processing => "processing",
            Self::PendingReview => "pending_review",
            Self::Published => "published",
            Self::Failed => "failed",
            Self::Archived => "archived",
        }
    }
}

/// 双状态 → 对外六值映射；判定顺序固定：failed → processing → uploaded → publish_status。
pub fn display_status(processing: ProcessingStatus, publish: PublishStatus) -> DocumentStatus {
    match processing {
        ProcessingStatus::Failed => DocumentStatus::Failed,
        ProcessingStatus::Processing => DocumentStatus::Processing,
        ProcessingStatus::Uploaded => DocumentStatus::Uploaded,
        ProcessingStatus::Succeeded => match publish {
            PublishStatus::PendingReview => DocumentStatus::PendingReview,
            PublishStatus::Published => DocumentStatus::Published,
            PublishStatus::Archived => DocumentStatus::Archived,
        },
    }
}

/// 入库任务状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Processing,
    Succeeded,
    Failed,
}

#[allow(clippy::should_implement_trait)]
impl JobStatus {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "processing" => Some(Self::Processing),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Processing => "processing",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }

    /// 合法任务迁移：queued→processing，processing→succeeded/failed，failed→queued（重试）。
    pub fn can_transition(self, to: Self) -> bool {
        matches!(
            (self, to),
            (Self::Queued, Self::Processing)
                | (Self::Processing, Self::Succeeded)
                | (Self::Processing, Self::Failed)
                | (Self::Processing, Self::Queued)
                | (Self::Failed, Self::Queued)
        )
    }
}

/// 入库阶段（仅表示当前阶段，不表示进度百分比）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStage {
    Parsing,
    Chunking,
    Embedding,
    Finalizing,
}

#[allow(clippy::should_implement_trait)]
impl JobStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Parsing => "parsing",
            Self::Chunking => "chunking",
            Self::Embedding => "embedding",
            Self::Finalizing => "finalizing",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "parsing" => Some(Self::Parsing),
            "chunking" => Some(Self::Chunking),
            "embedding" => Some(Self::Embedding),
            "finalizing" => Some(Self::Finalizing),
            _ => None,
        }
    }
}

/// 发布/归档/重处理前置规则错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeRuleError {
    ProcessingNotSucceeded,
    NoChunks,
    PublishStateNotPending,
    NotPublished,
    ReprocessWhilePublished,
    JobBusy,
}

impl KnowledgeRuleError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::ProcessingNotSucceeded => "文档尚未完成入库",
            Self::NoChunks => "文档没有可发布的片段",
            Self::PublishStateNotPending => "当前发布状态不允许该操作",
            Self::NotPublished => "仅已发布文档可归档",
            Self::ReprocessWhilePublished => "已发布文档须先归档再重新处理",
            Self::JobBusy => "文档已有进行中的入库任务",
        }
    }
}

/// 发布前置：处理状态为 succeeded 且有效片段数 > 0。
pub fn can_publish(
    processing: ProcessingStatus,
    chunk_count: i64,
) -> Result<(), KnowledgeRuleError> {
    if processing != ProcessingStatus::Succeeded {
        return Err(KnowledgeRuleError::ProcessingNotSucceeded);
    }
    if chunk_count <= 0 {
        return Err(KnowledgeRuleError::NoChunks);
    }
    Ok(())
}

/// 归档前置：仅已发布文档可归档（KI-D19 建议默认）。
pub fn can_archive(publish: PublishStatus) -> Result<(), KnowledgeRuleError> {
    match publish {
        PublishStatus::Published => Ok(()),
        PublishStatus::Archived => Err(KnowledgeRuleError::PublishStateNotPending),
        PublishStatus::PendingReview => Err(KnowledgeRuleError::NotPublished),
    }
}

/// 重处理前置：进行中任务拒绝；已发布文档须先归档（KI-D20 建议默认）。
pub fn can_reprocess(
    processing: ProcessingStatus,
    publish: PublishStatus,
    has_active_job: bool,
) -> Result<(), KnowledgeRuleError> {
    if has_active_job {
        return Err(KnowledgeRuleError::JobBusy);
    }
    if processing == ProcessingStatus::Processing {
        return Err(KnowledgeRuleError::JobBusy);
    }
    if publish == PublishStatus::Published {
        return Err(KnowledgeRuleError::ReprocessWhilePublished);
    }
    Ok(())
}

/// 文档字段校验错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeFieldError {
    pub field: &'static str,
    pub reason: String,
}

impl KnowledgeFieldError {
    fn new(field: &'static str, reason: impl Into<String>) -> Self {
        Self {
            field,
            reason: reason.into(),
        }
    }

    pub fn message(&self) -> String {
        format!("{}：{}", self.field, self.reason)
    }
}

/// 上传元数据（身份、学校范围与文件实体不在字段校验范围内）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentFields {
    pub title: String,
    pub issuing_authority: String,
    pub document_no: Option<String>,
    pub version_label: Option<String>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
}

/// 字段校验：按字符数计上限；空串与仅空白均拒绝。
pub fn validate_document_fields(fields: &DocumentFields) -> Result<(), KnowledgeFieldError> {
    validate_text("title", &fields.title, 200)?;
    validate_text("issuing_authority", &fields.issuing_authority, 200)?;
    if let Some(value) = fields.document_no.as_deref()
        && value.chars().count() > 100
    {
        return Err(KnowledgeFieldError::new("document_no", "不得超过 100 字符"));
    }
    if let Some(value) = fields.version_label.as_deref()
        && value.chars().count() > 50
    {
        return Err(KnowledgeFieldError::new(
            "version_label",
            "不得超过 50 字符",
        ));
    }
    if let (Some(from), Some(to)) = (fields.effective_from, fields.effective_to)
        && from > to
    {
        return Err(KnowledgeFieldError::new(
            "effective_to",
            "不得早于 effective_from",
        ));
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str, max: usize) -> Result<(), KnowledgeFieldError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(KnowledgeFieldError::new(field, "不能为空"));
    }
    if trimmed.chars().count() > max {
        return Err(KnowledgeFieldError::new(
            field,
            format!("不得超过 {max} 字符"),
        ));
    }
    Ok(())
}

/// 解析后的内容块。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedBlock {
    pub text: String,
    pub heading_level: Option<u8>,
    pub heading_text: Option<String>,
    pub article_no: Option<String>,
    pub page_no: Option<i32>,
}

/// 解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDocument {
    pub blocks: Vec<ParsedBlock>,
    pub page_count: Option<i32>,
}

/// 切分配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkConfig {
    pub max_chars: usize,
    pub overlap_chars: usize,
    pub min_chars: usize,
}

/// 切分结果（未含向量）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkDraft {
    pub chunk_index: i32,
    pub content: String,
    pub heading_path: Option<String>,
    pub article_no: Option<String>,
    pub page_no: Option<i32>,
}

/// 切分纯函数：标题/条款边界优先，超长按 `max_chars` 切并保留 `overlap_chars` 重叠。
pub fn split_blocks(blocks: &[ParsedBlock], config: &ChunkConfig) -> Vec<ChunkDraft> {
    let max = config.max_chars.max(1);
    let overlap = config.overlap_chars.min(max / 2);

    let mut drafts: Vec<ChunkDraft> = Vec::new();
    let mut current = String::new();
    let mut heading_path: Option<String> = None;
    let mut article_no: Option<String> = None;
    let mut page_no: Option<i32> = None;

    for block in blocks {
        if let Some(heading) = block.heading_text.as_deref() {
            heading_path = Some(heading.to_string());
        }
        if block.article_no.is_some() {
            article_no = block.article_no.clone();
        }
        if block.page_no.is_some() {
            page_no = block.page_no;
        }

        let text = block.text.trim();
        if text.is_empty() {
            continue;
        }

        if text.chars().count() > max {
            flush_chunk(
                &mut drafts,
                &mut current,
                &heading_path,
                &article_no,
                page_no,
                config,
            );
            for piece in split_long_text(text, max, overlap) {
                drafts.push(ChunkDraft {
                    chunk_index: drafts.len() as i32,
                    content: piece,
                    heading_path: heading_path.clone(),
                    article_no: article_no.clone(),
                    page_no,
                });
            }
            continue;
        }

        let extra = usize::from(!current.is_empty());
        if current.chars().count() + text.chars().count() + extra > max && !current.is_empty() {
            let tail = tail_chars(&current, overlap);
            flush_chunk(
                &mut drafts,
                &mut current,
                &heading_path,
                &article_no,
                page_no,
                config,
            );
            current = tail;
        }

        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(text);
    }

    flush_chunk(
        &mut drafts,
        &mut current,
        &heading_path,
        &article_no,
        page_no,
        config,
    );
    drafts
}

fn flush_chunk(
    drafts: &mut Vec<ChunkDraft>,
    current: &mut String,
    heading_path: &Option<String>,
    article_no: &Option<String>,
    page_no: Option<i32>,
    config: &ChunkConfig,
) {
    let content = current.trim();
    if content.is_empty() {
        current.clear();
        return;
    }

    // 过短片段并入上一片段，避免产生无意义碎片（配置 `min_chars`）。
    if let Some(last) = drafts.last_mut()
        && content.chars().count() < config.min_chars
    {
        last.content.push('\n');
        last.content.push_str(content);
        current.clear();
        return;
    }

    drafts.push(ChunkDraft {
        chunk_index: drafts.len() as i32,
        content: content.to_string(),
        heading_path: heading_path.clone(),
        article_no: article_no.clone(),
        page_no,
    });
    current.clear();
}

fn split_long_text(text: &str, max: usize, overlap: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let step = max.saturating_sub(overlap).max(1);
    let mut pieces = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let end = (start + max).min(chars.len());
        pieces.push(chars[start..end].iter().collect::<String>());
        if end == chars.len() {
            break;
        }
        start += step;
    }
    pieces
}

fn tail_chars(value: &str, count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    let chars: Vec<char> = value.chars().collect();
    let start = chars.len().saturating_sub(count);
    chars[start..].iter().collect()
}

/// 中文条款识别（`第X条`/`第X章`/`（一）`）；识别不到返回 `None`，不伪造。
pub fn detect_article_no(line: &str) -> Option<String> {
    let trimmed = line.trim();
    for marker in ["第", "（", "("] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            let end = rest.find(['条', '章', '）', ')'])?;
            let raw = &rest[..end];
            if raw.is_empty() || raw.chars().count() > 12 {
                continue;
            }
            // `end` 是字节偏移，需换算为字符数以正确截取多字节中文。
            let prefix_chars = raw.chars().count();
            let total_chars = marker.chars().count() + prefix_chars + 1;
            let suffix = trimmed.chars().nth(total_chars - 1)?;
            if matches!(suffix, '条' | '章' | '）' | ')') {
                return Some(trimmed.chars().take(total_chars).collect());
            }
        }
    }
    None
}

/// Markdown 标题识别：`#` 前缀，返回 (level, text)。
pub fn detect_markdown_heading(line: &str) -> Option<(u8, String)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|ch| *ch == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let text = trimmed[level..].trim();
    if text.is_empty() {
        return None;
    }
    Some((level as u8, text.to_string()))
}

/// 检测出的文件类型（扩展名由服务端决定，不使用用户原始文件名写路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedFileType {
    Txt,
    Md,
    Pdf,
}

impl DetectedFileType {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Md => "md",
            Self::Pdf => "pdf",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Txt => "text/plain",
            Self::Md => "text/markdown",
            Self::Pdf => "application/pdf",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "txt" => Some(Self::Txt),
            "md" | "markdown" => Some(Self::Md),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }
}

/// 文件安全检查错误（对外统一为"不支持的文件类型"/"文件过大"）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileCheckError {
    Unsupported,
    Empty,
    TooLarge,
    Executable,
}

/// 三重一致性校验：扩展名、声明 MIME、首字节内容。
pub fn inspect_file(
    extension: &str,
    declared_mime: Option<&str>,
    head_bytes: &[u8],
    size_bytes: u64,
    max_bytes: u64,
) -> Result<DetectedFileType, FileCheckError> {
    if size_bytes == 0 || head_bytes.is_empty() {
        return Err(FileCheckError::Empty);
    }
    if size_bytes > max_bytes {
        return Err(FileCheckError::TooLarge);
    }

    let kind = DetectedFileType::from_extension(extension).ok_or(FileCheckError::Unsupported)?;

    if let Some(mime) = declared_mime {
        let mime = mime
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if !mime.is_empty() {
            let allowed = match kind {
                DetectedFileType::Txt | DetectedFileType::Md => {
                    matches!(
                        mime.as_str(),
                        "text/plain" | "text/markdown" | "text/x-markdown"
                    )
                }
                DetectedFileType::Pdf => mime == "application/pdf",
            };
            if !allowed {
                return Err(FileCheckError::Unsupported);
            }
        }
    }

    if is_executable(head_bytes) {
        return Err(FileCheckError::Executable);
    }

    match kind {
        DetectedFileType::Pdf => {
            if head_bytes.starts_with(b"%PDF-") {
                Ok(kind)
            } else {
                Err(FileCheckError::Unsupported)
            }
        }
        DetectedFileType::Txt | DetectedFileType::Md => match std::str::from_utf8(head_bytes) {
            Ok(_) => Ok(kind),
            // 截断在多字节字符中间时，`error_len() == None` 视为合法文本。
            Err(err) if err.error_len().is_none() => Ok(kind),
            Err(_) => Err(FileCheckError::Unsupported),
        },
    }
}

fn is_executable(head: &[u8]) -> bool {
    head.starts_with(b"MZ")
        || head.starts_with(b"\x7fELF")
        || head.starts_with(&[0xFE, 0xED, 0xFA, 0xCE])
        || head.starts_with(&[0xFE, 0xED, 0xFA, 0xCF])
        || head.starts_with(&[0xCE, 0xFA, 0xED, 0xFE])
        || head.starts_with(&[0xCF, 0xFA, 0xED, 0xFE])
        || head.starts_with(b"#!")
}

/// 知识库管理身份：仅 `admin`。
pub fn is_knowledge_admin(actor: &crate::domain::user::CurrentUser) -> bool {
    use crate::domain::user::Role;
    actor
        .roles
        .iter()
        .any(|assignment| matches!(assignment.role, Role::Admin))
}

/// 是否可管理目标学校/校区范围。
///
/// 3 角色模型下 `admin` 为全局管理员，可管理所有范围；其余角色不可。
pub fn can_manage_document_scope(
    actor: &crate::domain::user::CurrentUser,
    _school_id: uuid::Uuid,
    _campus_id: Option<uuid::Uuid>,
) -> bool {
    use crate::domain::user::Role;
    actor
        .roles
        .iter()
        .any(|assignment| matches!(assignment.role, Role::Admin))
}

/// 文档实体（来自仓储，不含向量）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRecord {
    pub id: Uuid,
    pub school_id: Uuid,
    pub title: String,
    pub category: String,
    pub source_type: String,
    pub document_no: Option<String>,
    pub issuing_authority: String,
    pub version_label: Option<String>,
    pub original_file_name: String,
    pub storage_key: String,
    pub file_hash: String,
    pub mime_type: String,
    pub file_ext: String,
    pub size_bytes: i64,
    pub processing_status: ProcessingStatus,
    pub publish_status: PublishStatus,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub uploaded_by: Uuid,
    pub published_by: Option<Uuid>,
    pub published_at: Option<DateTime<Utc>>,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DocumentRecord {
    pub fn display_status(&self) -> DocumentStatus {
        display_status(self.processing_status, self.publish_status)
    }
}

/// 片段实体（`embedding` 仅在入库过程中使用，不对外返回）。
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub chunk_index: i32,
    pub content: String,
    pub heading_path: Option<String>,
    pub article_no: Option<String>,
    pub page_no: Option<i32>,
    pub embedding: Option<Vec<f32>>,
    pub embedding_model: Option<String>,
    pub embedding_dimensions: Option<i32>,
    pub superseded_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// 待补向量的活跃切片：只带 id 与正文，够调用 embedding 用。
///
/// 与「重新入库」的区别：回填**只写 `embedding` 三列**，不动正文、不重切分、
/// 不改文档状态，因此可以对已发布语料安全执行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEmbedding {
    pub chunk_id: Uuid,
    pub content: String,
}

/// 入库任务实体。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub status: JobStatus,
    pub stage: Option<JobStage>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub next_attempt_at: Option<DateTime<Utc>>,
    pub heartbeat_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 文档过滤条件。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentFilter {
    pub status: Option<DocumentStatus>,
    pub school_id: Option<Uuid>,
    /// 语料分类 slug；空表示不限。
    pub category: Option<String>,
    pub keyword: Option<String>,
    pub effective_date: Option<NaiveDate>,
}

/// 授权范围：`None` 表示不按该维度过滤；`Some(vec![])` 表示无任何可见数据。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentScope {
    pub school_ids: Option<Vec<Uuid>>,
}

/// 检索模式：配置了 Embedding 走向量，否则退化为关键词匹配。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetrievalMode {
    Vector,
    Keyword,
    /// 向量 + 关键词并行召回，RRF 融合。配置了 Embedding 时的默认模式。
    Hybrid,
}

impl RetrievalMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vector => "vector",
            Self::Keyword => "keyword",
            Self::Hybrid => "hybrid",
        }
    }
}

/// 检索入参。
#[derive(Debug, Clone)]
pub struct RetrievalQuery {
    pub text: String,
    pub limit: usize,
    /// 只在这些分类中检索（空表示不限）。
    pub categories: Vec<String>,
    /// 是否包含尚未发布的文档（管理端检索测试可开，学生端必须关）。
    pub include_unpublished: bool,
}

/// 单条检索命中（片段级）。
#[derive(Debug, Clone)]
pub struct RetrievalHit {
    pub chunk_id: Uuid,
    pub document_id: Uuid,
    pub document_title: String,
    pub category: String,
    pub source_type: String,
    pub heading_path: Option<String>,
    pub excerpt: String,
    pub score: f32,
}

/// 单次检索结果。
#[derive(Debug, Clone)]
pub struct RetrievalOutcome {
    pub mode: RetrievalMode,
    pub hits: Vec<RetrievalHit>,
    pub took_ms: u64,
    /// 语料库里是否存在已向量化的片段（用于前端提示"补向量"）。
    pub vector_ready: bool,
}

/// 单个分类的语料计数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryCount {
    pub category: String,
    pub total: i64,
    pub published: i64,
}

/// 知识库看板统计。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentStats {
    pub total: i64,
    pub published: i64,
    pub pending_review: i64,
    pub processing: i64,
    pub failed: i64,
    pub archived: i64,
    pub chunk_total: i64,
    /// 已带向量的片段数（0 表示当前是关键词检索模式）。
    pub embedded_chunk_total: i64,
    pub by_category: Vec<CategoryCount>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("valid date")
    }

    #[test]
    fn status_strings_round_trip_and_reject_unknown() {
        assert_eq!(
            ProcessingStatus::from_str("processing"),
            Some(ProcessingStatus::Processing)
        );
        assert_eq!(
            PublishStatus::from_str("archived"),
            Some(PublishStatus::Archived)
        );
        assert_eq!(
            DocumentStatus::from_str("pending_review").unwrap().as_str(),
            "pending_review"
        );
        assert!(ProcessingStatus::from_str("queued").is_none());
        assert!(JobStage::from_str("unknown").is_none());
    }

    #[test]
    fn display_status_follows_fixed_priority() {
        assert_eq!(
            display_status(ProcessingStatus::Failed, PublishStatus::Published),
            DocumentStatus::Failed
        );
        assert_eq!(
            display_status(ProcessingStatus::Processing, PublishStatus::Archived),
            DocumentStatus::Processing
        );
        assert_eq!(
            display_status(ProcessingStatus::Uploaded, PublishStatus::PendingReview),
            DocumentStatus::Uploaded
        );
        assert_eq!(
            display_status(ProcessingStatus::Succeeded, PublishStatus::PendingReview),
            DocumentStatus::PendingReview
        );
        assert_eq!(
            display_status(ProcessingStatus::Succeeded, PublishStatus::Published),
            DocumentStatus::Published
        );
        assert_eq!(
            display_status(ProcessingStatus::Succeeded, PublishStatus::Archived),
            DocumentStatus::Archived
        );
    }

    #[test]
    fn job_state_machine_allows_only_expected_transitions() {
        assert!(JobStatus::Queued.can_transition(JobStatus::Processing));
        assert!(JobStatus::Processing.can_transition(JobStatus::Succeeded));
        assert!(JobStatus::Processing.can_transition(JobStatus::Failed));
        assert!(JobStatus::Processing.can_transition(JobStatus::Queued));
        assert!(JobStatus::Failed.can_transition(JobStatus::Queued));
        assert!(!JobStatus::Queued.can_transition(JobStatus::Succeeded));
        assert!(!JobStatus::Succeeded.can_transition(JobStatus::Processing));
    }

    #[test]
    fn publish_requires_succeeded_and_chunks() {
        assert!(can_publish(ProcessingStatus::Succeeded, 3).is_ok());
        assert_eq!(
            can_publish(ProcessingStatus::Processing, 3),
            Err(KnowledgeRuleError::ProcessingNotSucceeded)
        );
        assert_eq!(
            can_publish(ProcessingStatus::Succeeded, 0),
            Err(KnowledgeRuleError::NoChunks)
        );
    }

    #[test]
    fn archive_requires_published() {
        assert!(can_archive(PublishStatus::Published).is_ok());
        assert_eq!(
            can_archive(PublishStatus::PendingReview),
            Err(KnowledgeRuleError::NotPublished)
        );
    }

    #[test]
    fn reprocess_rejects_busy_and_published() {
        assert!(
            can_reprocess(
                ProcessingStatus::Failed,
                PublishStatus::PendingReview,
                false
            )
            .is_ok()
        );
        assert_eq!(
            can_reprocess(ProcessingStatus::Failed, PublishStatus::PendingReview, true),
            Err(KnowledgeRuleError::JobBusy)
        );
        assert_eq!(
            can_reprocess(ProcessingStatus::Succeeded, PublishStatus::Published, false),
            Err(KnowledgeRuleError::ReprocessWhilePublished)
        );
    }

    #[test]
    fn document_fields_validate_trimmed_length_and_dates() {
        let valid = DocumentFields {
            title: "学生手册".into(),
            issuing_authority: "教务处".into(),
            document_no: Some("X-1".into()),
            version_label: Some("2026".into()),
            effective_from: Some(date(2026, 9, 1)),
            effective_to: None,
        };
        assert!(validate_document_fields(&valid).is_ok());

        let blank = DocumentFields {
            title: "   ".into(),
            ..valid.clone()
        };
        assert_eq!(validate_document_fields(&blank).unwrap_err().field, "title");

        let long_title = DocumentFields {
            title: "x".repeat(201),
            ..valid.clone()
        };
        assert_eq!(
            validate_document_fields(&long_title).unwrap_err().field,
            "title"
        );

        let reversed = DocumentFields {
            effective_from: Some(date(2026, 10, 1)),
            effective_to: Some(date(2026, 9, 1)),
            ..valid
        };
        assert_eq!(
            validate_document_fields(&reversed).unwrap_err().field,
            "effective_to"
        );
    }

    fn block(text: &str) -> ParsedBlock {
        ParsedBlock {
            text: text.to_string(),
            heading_level: None,
            heading_text: None,
            article_no: None,
            page_no: None,
        }
    }

    #[test]
    fn split_keeps_text_and_indexes_are_continuous() {
        let cfg = ChunkConfig {
            max_chars: 20,
            overlap_chars: 4,
            min_chars: 1,
        };
        let blocks = vec![block("第一段内容比较长需要切分处理"), block("第二段")];
        let drafts = split_blocks(&blocks, &cfg);
        assert!(!drafts.is_empty());
        for (index, draft) in drafts.iter().enumerate() {
            assert_eq!(draft.chunk_index, index as i32);
        }
        let joined: String = drafts.iter().map(|draft| draft.content.clone()).collect();
        assert!(joined.contains("第一段内容"));
        assert!(joined.contains("第二段"));
    }

    #[test]
    fn split_long_single_block_respects_max_and_overlap() {
        let cfg = ChunkConfig {
            max_chars: 10,
            overlap_chars: 2,
            min_chars: 1,
        };
        let drafts = split_blocks(&[block(&"字".repeat(25))], &cfg);
        assert!(drafts.len() >= 3);
        assert!(
            drafts
                .iter()
                .all(|draft| draft.content.chars().count() <= 10)
        );
    }

    #[test]
    fn heading_and_article_are_detected_but_not_fabricated() {
        assert_eq!(
            detect_article_no("第十二条 学生申请"),
            Some("第十二条".into())
        );
        assert_eq!(detect_article_no("（一）总则"), Some("（一）".into()));
        assert_eq!(detect_article_no("普通正文"), None);
        assert_eq!(
            detect_markdown_heading("## 第三章 学籍"),
            Some((2, "第三章 学籍".to_string()))
        );
        assert_eq!(detect_markdown_heading("正文"), None);
    }

    #[test]
    fn file_inspection_rejects_forged_and_executable_content() {
        assert_eq!(
            inspect_file("md", Some("text/markdown"), "# 标题".as_bytes(), 9, 100),
            Ok(DetectedFileType::Md)
        );
        assert_eq!(
            inspect_file("pdf", Some("application/pdf"), b"%PDF-1.7", 8, 100),
            Ok(DetectedFileType::Pdf)
        );
        assert_eq!(
            inspect_file("pdf", Some("application/pdf"), b"not a pdf", 9, 100),
            Err(FileCheckError::Unsupported)
        );
        assert_eq!(
            inspect_file("exe", Some("application/octet-stream"), b"MZ", 2, 100),
            Err(FileCheckError::Unsupported)
        );
        assert_eq!(
            inspect_file("txt", Some("text/plain"), b"MZ\x90", 3, 100),
            Err(FileCheckError::Executable)
        );
        assert_eq!(
            inspect_file("txt", Some("text/plain"), b"", 0, 100),
            Err(FileCheckError::Empty)
        );
        assert_eq!(
            inspect_file("txt", Some("text/plain"), b"ok", 200, 100),
            Err(FileCheckError::TooLarge)
        );
    }
}

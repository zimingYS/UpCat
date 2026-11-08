//! 领域端口（trait）：由 `infrastructure` 实现，供 `application` 依赖。

use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::auth::{Account, NewAccount, NewSession, Session};
use crate::domain::dashboard::{AdminRecentDoc, AdminStats};
use crate::domain::institution::{
    AdmissionRecord, InstitutionDetail, InstitutionFilter, InstitutionSummary, UpsertInstitution,
    UpsertMajor,
};
use crate::domain::job::{JobFacets, JobFilter, JobInput, JobRecord as JobPostRecord, JobStats};
use crate::domain::knowledge::{
    ChunkRecord, DetectedFileType, DocumentFilter, DocumentRecord, DocumentScope, DocumentStats,
    JobRecord, JobStage, ParsedDocument, RetrievalHit,
};
use crate::domain::notification::{NotificationFilter, NotificationListResult};
use crate::domain::tag::{Tag, TagChip, UpsertTag};
use crate::domain::user::{Profile, RoleAssignment};
use crate::domain::user_manage::{CreateUserCmd, UpdateUserCmd, UserListFilter, UserRecord};

/// 分页参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub page: u32,
    pub page_size: u32,
}

impl Page {
    pub const MAX_PAGE_SIZE: u32 = 100;
    pub fn offset(self) -> i64 {
        i64::from(self.page.saturating_sub(1)) * i64::from(self.page_size)
    }
}

/// 分页结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageResult<T> {
    pub items: Vec<T>,
    pub total: i64,
}

/// 密码哈希端口。
pub trait PasswordHasher: Send + Sync {
    fn hash(&self, password: &str) -> Result<String, PortError>;
    /// 校验；哈希格式非法时返回 `Err(PortError::InvalidHash)`（视为校验失败）。
    fn verify(&self, password: &str, hash: &str) -> Result<bool, PortError>;
}

/// 会话令牌端口：签发不透明令牌，并计算其不可逆指纹用于存储与查询。
pub trait TokenService: Send + Sync {
    fn issue(&self) -> String;
    fn fingerprint(&self, token: &str) -> Result<String, PortError>;
    /// 令牌形态是否符合签发格式（用于在无数据库时快速拒绝明显伪造值）。
    fn is_well_formed(&self, token: &str) -> bool;
}

/// 图形验证码 DTO：仅含对外可见字段，**不含答案**（防止上层泄露）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captcha {
    pub code_key: String,
    pub captcha_picture: String,
}

/// 图形验证码端口：发放与一次性校验。
#[async_trait]
pub trait CaptchaIssuer: Send + Sync {
    /// 发放一张验证码；答案仅存于实现内部，不出现在返回结构中。
    async fn issue(&self) -> Result<Captcha, PortError>;
    /// 一次性校验：命中即消费（同一 `code_key` 再次校验必失败）。
    async fn verify(&self, code_key: &str, answer: &str) -> Result<bool, PortError>;
}

/// 端口错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// 哈希/令牌格式非法。
    InvalidHash,
    Failure(String),
}

/// 仓储错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoError {
    /// 数据库不可用（未配置连接池或连接失败）。
    Unavailable,
    /// 唯一约束冲突（如用户名已存在）。
    Conflict,
    /// 资源不存在。
    NotFound,
    Database(String),
}

pub type RepoResult<T> = Result<T, RepoError>;

#[async_trait]
pub trait AccountRepo: Send + Sync {
    async fn find_by_username(&self, username: &str) -> RepoResult<Option<Account>>;
    async fn find_by_id(&self, user_id: Uuid) -> RepoResult<Option<Account>>;
    /// 创建账号（含默认 student 角色）；用户名冲突返回 `RepoError::Conflict`。
    async fn create(&self, account: &NewAccount) -> RepoResult<()>;
}

#[async_trait]
pub trait SessionRepo: Send + Sync {
    async fn create(&self, session: &NewSession) -> RepoResult<()>;
    async fn find_by_fingerprint(&self, fingerprint: &str) -> RepoResult<Option<Session>>;
    /// 撤销会话，返回是否有行被更新（幂等）。
    async fn revoke_by_fingerprint(&self, fingerprint: &str) -> RepoResult<bool>;
    async fn touch_last_used(&self, fingerprint: &str) -> RepoResult<()>;
}

#[async_trait]
pub trait IdentityRepo: Send + Sync {
    async fn load_roles(&self, user_id: Uuid) -> RepoResult<Vec<RoleAssignment>>;
    async fn load_profile(&self, user_id: Uuid) -> RepoResult<Option<Profile>>;
}

/// 学校只读仓储：首页聚合读取学校名（不引入写路径）。
#[async_trait]
pub trait SchoolRepo: Send + Sync {
    /// 取学校名；不存在返回 `None`（不泄露资源存在性）。
    async fn find_name(&self, school_id: Uuid) -> RepoResult<Option<String>>;
    /// 列出全部学校（id + name）。
    async fn list_all(&self) -> RepoResult<Vec<(Uuid, String)>>;
}

// ---------------------------------------------------------------------------
// B6 知识库入库端口（AI / 存储 / 解析 / 仓储 / 审计）
// ---------------------------------------------------------------------------

/// 模型调用错误：仅受控分类，**不携带上游报文、URL、密钥**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderError {
    NotConfigured,
    Unauthorized,
    RateLimited,
    Timeout,
    Upstream,
    InvalidResponse,
    DimensionMismatch,
}

/// Chat 消息（能力预留，本轮不做问答编排）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Embedding 端口。
#[async_trait]
pub trait EmbeddingProvider: Send + Sync {
    fn model_id(&self) -> &str;
    fn dimensions(&self) -> usize;
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, ProviderError>;
}

/// Chat 端口（本轮仅能力预留）。
#[async_trait]
pub trait ChatProvider: Send + Sync {
    async fn complete(&self, messages: &[ChatMessage]) -> Result<String, ProviderError>;
}

/// 文档存储错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    InvalidKey,
    Io,
}

/// 文档存储端口：只返回相对 key，不暴露绝对路径。
#[async_trait]
pub trait DocumentStorage: Send + Sync {
    async fn put(&self, key: &str, bytes: &[u8]) -> Result<(), StorageError>;
    async fn read(&self, key: &str) -> Result<Vec<u8>, StorageError>;
    async fn delete(&self, key: &str) -> Result<(), StorageError>;
}

/// 文档解析错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Unsupported,
    Corrupt,
    Empty,
}

/// 文档解析端口。
#[async_trait]
pub trait DocumentParser: Send + Sync {
    async fn parse(
        &self,
        bytes: &[u8],
        kind: DetectedFileType,
    ) -> Result<ParsedDocument, ParseError>;
}

/// 文件哈希端口（SHA-256 hex）。
pub trait DocumentHasher: Send + Sync {
    fn sha256_hex(&self, bytes: &[u8]) -> String;
}

/// 新建文档写入命令（身份与范围已由用例校验）。
#[derive(Debug, Clone)]
pub struct NewDocument {
    pub school_id: Uuid,
    pub title: String,
    /// 语料分类 slug（见 `domain::knowledge::normalize_category`）。
    pub category: String,
    pub document_no: Option<String>,
    pub issuing_authority: String,
    pub version_label: Option<String>,
    pub original_file_name: String,
    pub storage_key: String,
    pub file_hash: String,
    pub mime_type: String,
    pub file_ext: String,
    pub size_bytes: i64,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub uploaded_by: Uuid,
}

/// 上传受理结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatedDocument {
    pub document_id: Uuid,
    pub job_id: Uuid,
}

/// 新建片段。
///
/// 向量三元组同时为 `Some` 或同时为 `None`：未配置 Embedding 服务时先只切分不向量化，
/// 检索走关键词兜底，之后可通过"重新入库"补向量。
#[derive(Debug, Clone)]
pub struct NewChunk {
    pub chunk_index: i32,
    pub content: String,
    pub heading_path: Option<String>,
    pub article_no: Option<String>,
    pub page_no: Option<i32>,
    pub embedding: Option<Vec<f32>>,
    pub embedding_model: Option<String>,
    pub embedding_dimensions: Option<i32>,
}

/// 入库成功写入命令：软失效旧片段 + 插入新片段 + 任务成功（单事务）。
#[derive(Debug, Clone)]
pub struct SucceededIngestion {
    pub job_id: Uuid,
    pub document_id: Uuid,
    pub document_version: Option<String>,
    pub chunks: Vec<NewChunk>,
}

/// 文档 + 片段统计（列表页一次查询取回，避免 N+1）。
#[derive(Debug, Clone)]
pub struct DocumentWithStats {
    pub document: DocumentRecord,
    pub chunk_count: i64,
    pub char_count: i64,
    /// 已带向量的片段数（0 表示待向量化）。
    pub embedded_count: i64,
}

/// 文档元数据更新命令（文件本体不可改，只改描述字段）。
#[derive(Debug, Clone)]
pub struct DocumentMetadataUpdate {
    pub document_id: Uuid,
    pub title: String,
    pub category: String,
    pub issuing_authority: String,
    pub document_no: Option<String>,
    pub version_label: Option<String>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
}

/// 片段检索过滤条件。
///
/// `query_vec = Some` 走向量检索（pgvector 余弦），`None` 走关键词兜底（trigram / ILIKE）。
#[derive(Debug, Clone)]
pub struct RetrievalFilter {
    pub query_vec: Option<Vec<f32>>,
    /// 原始查询串（ILIKE 全串匹配用）
    pub keyword: Option<String>,
    /// 查询串的滑窗候选词（中文无分词器的关键词召回兜底）
    pub keywords: Vec<String>,
    pub categories: Vec<String>,
    pub include_unpublished: bool,
    pub limit: i64,
}

/// 条件更新结果（发布/归档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateOutcome {
    Applied,
    AlreadyInState,
    Conflict,
    NotFound,
}

/// 审计条目（仅非敏感元数据）。
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub actor_id: Uuid,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Uuid,
    pub request_id: Option<String>,
    pub metadata: Option<String>,
}

/// 审计端口：失败不阻断主流程，由实现记录告警。
#[async_trait]
pub trait AuditRepo: Send + Sync {
    async fn record(&self, entry: &AuditEntry) -> RepoResult<()>;
}

/// 知识库文档仓储。
#[async_trait]
pub trait KnowledgeRepo: Send + Sync {
    /// 事务内插入文档 + 任务（`queued`）；唯一冲突返回 `RepoError::Conflict`。
    async fn create_with_job(
        &self,
        document: &NewDocument,
        max_attempts: i32,
    ) -> RepoResult<CreatedDocument>;
    async fn find_by_id(&self, document_id: Uuid) -> RepoResult<Option<DocumentRecord>>;
    async fn list_by_scope(
        &self,
        scope: &DocumentScope,
        filter: &DocumentFilter,
        page: Page,
    ) -> RepoResult<PageResult<DocumentWithStats>>;
    async fn count_active_chunks(&self, document_id: Uuid) -> RepoResult<i64>;
    async fn list_chunks(&self, document_id: Uuid) -> RepoResult<Vec<ChunkRecord>>;
    async fn latest_job(&self, document_id: Uuid) -> RepoResult<Option<JobRecord>>;
    async fn apply_publish(&self, document_id: Uuid, actor_id: Uuid) -> RepoResult<StateOutcome>;
    async fn apply_archive(&self, document_id: Uuid, actor_id: Uuid) -> RepoResult<StateOutcome>;
    /// 为文档创建新任务（进行中唯一）；冲突返回 `RepoError::Conflict`。
    async fn create_reprocess_job(&self, document_id: Uuid, max_attempts: i32) -> RepoResult<Uuid>;
    /// 更新文档描述字段；文档不存在返回 `StateOutcome::NotFound`。
    async fn update_metadata(&self, input: &DocumentMetadataUpdate) -> RepoResult<StateOutcome>;
    /// 删除文档及其全部片段（物理删除，文件本体由用例另行清理）。
    async fn delete_document(&self, document_id: Uuid) -> RepoResult<bool>;
    /// 知识库看板统计（全库口径，权限由用例校验）。
    async fn stats(&self) -> RepoResult<DocumentStats>;
    /// 片段级检索。
    async fn search_chunks(&self, filter: &RetrievalFilter) -> RepoResult<Vec<RetrievalHit>>;
    /// 已带向量的有效片段总数。
    async fn count_embedded_chunks(&self) -> RepoResult<i64>;
}

/// 入库任务仓储。
#[async_trait]
pub trait IngestionJobRepo: Send + Sync {
    /// 条件领取：`queued` 且到期，`FOR UPDATE SKIP LOCKED`，置 `processing` 并 `attempts+1`。
    async fn claim_next(&self) -> RepoResult<Option<JobRecord>>;
    async fn heartbeat(&self, job_id: Uuid) -> RepoResult<()>;
    async fn advance_stage(&self, job_id: Uuid, stage: JobStage) -> RepoResult<()>;
    /// 单事务：软失效旧片段 + 插入新片段 + 任务成功 + 文档 `succeeded`。
    async fn mark_succeeded(&self, input: &SucceededIngestion) -> RepoResult<()>;
    /// 失败落库：可重试且未达上限 → `queued`，否则 `failed`。
    async fn mark_failed(
        &self,
        job_id: Uuid,
        document_id: Uuid,
        error_code: &str,
        error_message: &str,
        retryable: bool,
    ) -> RepoResult<()>;
    /// 回收心跳过期的 `processing` 任务。
    async fn reclaim_stale(&self, stale_seconds: u64) -> RepoResult<usize>;
}

// ---------------------------------------------------------------------------
// 业务仓储端口（2026-11-08 由各 domain 模块收敛至此统一收口；
// 原 domain 模块保留 `pub use` 再导出，既有引用路径不受影响）
// ---------------------------------------------------------------------------

/// 院校专业库仓储端口。
#[async_trait]
pub trait InstitutionRepo: Send + Sync {
    /// 分页筛选院校列表；`viewer_id` 用于携带收藏状态（非学生可传 None）。
    async fn list_institutions(
        &self,
        filter: &InstitutionFilter,
        viewer_id: Option<Uuid>,
    ) -> RepoResult<(Vec<InstitutionSummary>, i64)>;

    /// 院校详情（含全部专业）。
    async fn get_institution(
        &self,
        id: Uuid,
        viewer_id: Option<Uuid>,
    ) -> RepoResult<Option<InstitutionDetail>>;

    /// 某专业历年录取数据（按年份倒序）。
    async fn list_admissions(&self, major_id: Uuid) -> RepoResult<Vec<AdmissionRecord>>;

    /// 管理员：新建院校（名称唯一，冲突返回 Conflict）。
    async fn create_institution(&self, cmd: &UpsertInstitution) -> RepoResult<Uuid>;

    /// 管理员：更新院校。
    async fn update_institution(&self, id: Uuid, cmd: &UpsertInstitution) -> RepoResult<()>;

    /// 管理员：删除院校（级联删除专业与录取数据）。
    async fn delete_institution(&self, id: Uuid) -> RepoResult<()>;

    /// 管理员：新建专业（同校同名冲突返回 Conflict）。
    async fn create_major(&self, cmd: &UpsertMajor) -> RepoResult<Uuid>;

    /// 管理员：删除专业。
    async fn delete_major(&self, id: Uuid) -> RepoResult<()>;

    /// 学生：收藏/取消收藏院校（toggle），返回操作后的收藏状态。
    async fn toggle_favorite(&self, student_id: Uuid, institution_id: Uuid) -> RepoResult<bool>;

    /// 学生：收藏列表（升序按收藏时间）。
    async fn list_favorites(&self, student_id: Uuid) -> RepoResult<Vec<InstitutionSummary>>;
}

/// 职位仓储端口。
#[async_trait]
pub trait JobRepo: Send + Sync {
    /// 分页列出职位；`filter.status` 为 `None` 时返回全部状态，
    /// `filter.publisher_id` 精确限定发布人，`filter.visible_to` 做非管理员可见性收窄。
    async fn list_jobs(&self, filter: &JobFilter) -> RepoResult<PageResult<JobPostRecord>>;

    /// 单条职位（含标签），不存在返回 `None`。
    async fn find_job(&self, id: Uuid) -> RepoResult<Option<JobPostRecord>>;

    /// 新建职位（含标签绑定，事务内完成）。
    async fn create_job(
        &self,
        publisher_id: Uuid,
        input: &JobInput,
        status: &str,
    ) -> RepoResult<Uuid>;

    /// 更新职位（含标签覆盖式重绑）。
    async fn update_job(&self, id: Uuid, input: &JobInput) -> RepoResult<StateOutcome>;

    /// 变更状态；发布时回填 `published_at`（仅首次）。
    async fn set_job_status(&self, id: Uuid, status: &str) -> RepoResult<StateOutcome>;

    /// 物理删除职位（`job_tags` 级联）。
    async fn delete_job(&self, id: Uuid) -> RepoResult<bool>;

    /// 各状态数量统计；两个 `None` 时统计全站，
    /// `visible_to` 用于教师「全站视角」下把不可见的他人草稿排除在计数之外。
    async fn job_stats(
        &self,
        publisher_id: Option<Uuid>,
        visible_to: Option<Uuid>,
    ) -> RepoResult<JobStats>;

    /// 学生端筛选分面：类目 / 城市 / 月薪档 / 职位类型在已发布职位中的计数。
    async fn job_facets(&self) -> RepoResult<JobFacets>;
}

/// 通知仓储端口：按用户隔离的列表查询与标记已读。
#[async_trait]
pub trait NotificationRepo: Send + Sync {
    /// 按用户分页查询通知；`unread_count` 为该用户全部未读数（不受 filter 影响）。
    async fn list_by_user(
        &self,
        user_id: Uuid,
        filter: &NotificationFilter,
    ) -> RepoResult<NotificationListResult>;
    /// 标记单条通知已读；返回是否有行被更新（false 表示不存在/已读/越权）。
    async fn mark_read(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool>;
}

/// 标签仓储端口。
#[async_trait]
pub trait TagRepo: Send + Sync {
    /// 标签列表；`include_disabled = false` 时仅返回启用中的标签（三端筛选用）。
    /// `kind = None` 时返回所有分类，否则仅返回该分类下的标签。
    async fn list_tags(&self, include_disabled: bool, kind: Option<&str>) -> RepoResult<Vec<Tag>>;

    /// 新建标签（`slug` 唯一，冲突返回 Conflict）。
    async fn create_tag(&self, cmd: &UpsertTag) -> RepoResult<Uuid>;

    /// 更新标签（按 id）。
    async fn update_tag(&self, id: Uuid, cmd: &UpsertTag) -> RepoResult<()>;

    /// 删除标签（级联解除院校关联）。
    async fn delete_tag(&self, id: Uuid) -> RepoResult<()>;

    /// 覆盖式设置某院校的标签集合（先删后插，事务内完成）。
    async fn set_institution_tags(&self, institution_id: Uuid, tag_ids: &[Uuid]) -> RepoResult<()>;

    /// 某院校当前标签（按 sort、name 排序）。
    async fn tags_of_institution(&self, institution_id: Uuid) -> RepoResult<Vec<TagChip>>;
}

/// 用户管理仓储端口。
#[async_trait]
pub trait UserManageRepo: Send + Sync {
    async fn list(&self, filter: &UserListFilter) -> RepoResult<Vec<UserRecord>>;
    async fn count(&self, filter: &UserListFilter) -> RepoResult<i64>;
    async fn create(&self, cmd: &CreateUserCmd) -> RepoResult<UserRecord>;
    async fn update(&self, id: Uuid, cmd: &UpdateUserCmd) -> RepoResult<UserRecord>;
    async fn toggle_status(&self, id: Uuid) -> RepoResult<UserRecord>;
    async fn delete(&self, id: Uuid) -> RepoResult<()>;
}

/// 管理员工作台只读仓储（聚合统计 + 最近文档）。
#[async_trait]
pub trait AdminDashboardRepo: Send + Sync {
    /// 统计卡片：文档总数 / 有效片段数 / 待审核数 / 会话消息总数。
    async fn load_stats(&self) -> RepoResult<AdminStats>;
    /// 最近入库文档（按创建时间倒序）。
    async fn recent_documents(&self, limit: i64) -> RepoResult<Vec<AdminRecentDoc>>;
}

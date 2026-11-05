//! 领域端口（trait）：由 `infrastructure` 实现，供 `application` 依赖。

use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::auth::{Account, NewAccount, NewSession, Session};
use crate::domain::dashboard::RepairStatusCount;
use crate::domain::knowledge::{
    ChunkRecord, DetectedFileType, DocumentFilter, DocumentRecord, DocumentScope, JobRecord,
    JobStage, ParsedDocument,
};
use crate::domain::repair::{
    AssignRequest, CreatedTicket, NewRepairTicket, RepairCategory, RepairStatus, RepairTicket,
    RepairTicketEvent, TicketFilter, TicketScope, TransitionOutcome, TransitionRequest,
};
pub use crate::domain::repair::{Page, PageResult};
use crate::domain::schedule::{CourseSchedule, SectionTime, Semester};
use crate::domain::user::{Profile, RoleAssignment};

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
/// 学期仓储：判定当前学期与按 id 取学期。
#[async_trait]
pub trait SemesterRepo: Send + Sync {
    /// 查 `date ∈ [start_date, end_date]` 的学期（含端点）；多条时取开始日期最近的一条。
    async fn find_current_on(&self, date: NaiveDate) -> RepoResult<Option<Semester>>;
    /// 按 id 取学期；不存在返回 `None`（不泄露资源存在性）。
    async fn find_by_id(&self, semester_id: Uuid) -> RepoResult<Option<Semester>>;
}

/// 节次时间配置仓储（时间一律来自数据库，D06）。
#[async_trait]
pub trait SectionTimeRepo: Send + Sync {
    async fn list_by_semester(&self, semester_id: Uuid) -> RepoResult<Vec<SectionTime>>;
}

/// 课程安排仓储：按 (学生, 学期, 星期集合) 取本人课程。
#[async_trait]
pub trait CourseScheduleRepo: Send + Sync {
    async fn list_by_student_semester(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
        weekdays: &[i16],
    ) -> RepoResult<Vec<CourseSchedule>>;
}
/// 报修分类仓储：按学校（可选校区）范围查询可用分类。
#[async_trait]
pub trait RepairCategoryRepo: Send + Sync {
    async fn list_available(
        &self,
        school_id: Uuid,
        campus_id: Option<Uuid>,
    ) -> RepoResult<Vec<RepairCategory>>;
    /// 管理员按管理范围查询：`None` = 全局（所有启用分类），`Some(ids)` = 指定学校集合。
    async fn list_by_schools(
        &self,
        school_ids: Option<&[Uuid]>,
    ) -> RepoResult<Vec<RepairCategory>>;
    /// 取"范围内且启用"的分类；不存在返回 `None`（不泄露资源存在性）。
    async fn find_available(
        &self,
        category_id: Uuid,
        school_id: Uuid,
    ) -> RepoResult<Option<RepairCategory>>;
}

/// 报修工单仓储：读取 + 事务内创建 / 状态迁移。
#[async_trait]
pub trait RepairTicketRepo: Send + Sync {
    /// 事务内：插入工单 + 写入创建事件；幂等键命中返回 `RepoError::Conflict`。
    async fn create(&self, cmd: &NewRepairTicket) -> RepoResult<CreatedTicket>;
    async fn find_by_id(&self, ticket_id: Uuid) -> RepoResult<Option<RepairTicket>>;
    async fn list_by_creator(
        &self,
        creator_id: Uuid,
        status: Option<RepairStatus>,
        page: Page,
    ) -> RepoResult<PageResult<RepairTicket>>;
    async fn list_by_scope(
        &self,
        scope: &TicketScope,
        filter: &TicketFilter,
        page: Page,
    ) -> RepoResult<PageResult<RepairTicket>>;
    /// 事务内：条件更新状态（按影响行数判冲突）+ 写入迁移事件。
    async fn apply_transition(&self, request: &TransitionRequest) -> RepoResult<TransitionOutcome>;
    /// 事务内：条件更新 `assignee_id` + 写入分派事件（**状态不变**）。
    async fn assign(&self, request: &AssignRequest) -> RepoResult<TransitionOutcome>;
    /// 只读事实：被分派人是否为"覆盖该学校"的报修管理员（`service_admin`/`system_admin`，含 `global`）。
    /// 仅返回事实，业务判定留在 `application`（避免端口承载规则）。
    async fn assignee_manages_school(&self, assignee_id: Uuid, school_id: Uuid)
    -> RepoResult<bool>;
}

/// 工单事件仓储：只读，按时间升序（事件只追加，无 UPDATE/DELETE 路径）。
#[async_trait]
pub trait RepairEventRepo: Send + Sync {
    async fn list_by_ticket(&self, ticket_id: Uuid) -> RepoResult<Vec<RepairTicketEvent>>;
}
/// 学校只读仓储：首页聚合读取学校名（不引入写路径）。
#[async_trait]
pub trait SchoolRepo: Send + Sync {
    /// 取学校名；不存在返回 `None`（不泄露资源存在性）。
    async fn find_name(&self, school_id: Uuid) -> RepoResult<Option<String>>;
    /// 列出全部学校（id + name）。
    async fn list_all(&self) -> RepoResult<Vec<(Uuid, String)>>;
}

/// 本人报修状态计数只读仓储。
#[async_trait]
pub trait RepairSummaryRepo: Send + Sync {
    /// 一次 `GROUP BY status` 统计本人（`creator_id`）各状态工单数；**恒以 `creator_id` 限定**。
    async fn count_by_creator(&self, creator_id: Uuid) -> RepoResult<Vec<RepairStatusCount>>;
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
    pub campus_id: Option<Uuid>,
    pub title: String,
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

/// 新建片段（含向量）。
#[derive(Debug, Clone)]
pub struct NewChunk {
    pub chunk_index: i32,
    pub content: String,
    pub heading_path: Option<String>,
    pub article_no: Option<String>,
    pub page_no: Option<i32>,
    pub embedding: Vec<f32>,
    pub embedding_model: String,
    pub embedding_dimensions: i32,
}

/// 入库成功写入命令：软失效旧片段 + 插入新片段 + 任务成功（单事务）。
#[derive(Debug, Clone)]
pub struct SucceededIngestion {
    pub job_id: Uuid,
    pub document_id: Uuid,
    pub document_version: Option<String>,
    pub chunks: Vec<NewChunk>,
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
    ) -> RepoResult<PageResult<DocumentRecord>>;
    async fn count_active_chunks(&self, document_id: Uuid) -> RepoResult<i64>;
    async fn list_chunks(&self, document_id: Uuid) -> RepoResult<Vec<ChunkRecord>>;
    async fn latest_job(&self, document_id: Uuid) -> RepoResult<Option<JobRecord>>;
    async fn apply_publish(&self, document_id: Uuid, actor_id: Uuid) -> RepoResult<StateOutcome>;
    async fn apply_archive(&self, document_id: Uuid, actor_id: Uuid) -> RepoResult<StateOutcome>;
    /// 为文档创建新任务（进行中唯一）；冲突返回 `RepoError::Conflict`。
    async fn create_reprocess_job(&self, document_id: Uuid, max_attempts: i32) -> RepoResult<Uuid>;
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

//! 简历领域模型与仓储端口。
//!
//! 状态机（对应 `resumes.status` CHECK）：
//! `draft`（草稿）→ `pending`（待审核）→ `approved`（已通过）
//!                                   ↘ `needs_revision`（需修改）
//!
//! 审核每次追加一条 `resume_reviews`（`round` 在同一简历内递增），
//! 历史批注只增不改，保证审核过程可追溯。

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 简历记录（管理端列表 / 详情共用）。
#[derive(Debug, Clone)]
pub struct ResumeRecord {
    pub id: Uuid,
    pub student_id: Uuid,
    pub student_name: String,
    /// 学生头像相对路径，None = 未设置。
    pub student_avatar_url: Option<String>,
    pub student_no: Option<String>,
    pub major: Option<String>,
    pub grade: Option<String>,
    // ---- 学生档案补充（管理端/教师端「学生档案」侧栏用）----
    pub class_name: Option<String>,
    pub gpa: Option<f64>,
    pub goal_direction: Option<String>,
    pub skill_tags: Vec<String>,
    /// 最近一次霍兰德测评代码（如 `IRC`）；未测评 None。
    pub holland_code: Option<String>,
    pub title: String,
    /// `draft` / `pending` / `approved` / `needs_revision`
    pub status: String,
    pub is_primary: bool,
    /// `online` / `upload`
    pub source: String,
    pub template: String,
    pub version: i32,
    /// 结构化正文：`{"sections":[{"title":"教育经历","items":["…"]}]}`
    pub content: Value,
    pub created_at: DateTime<Utc>,
    /// 最后更新时间；当前作为「提交时间」展示（提交即更新状态）。
    pub updated_at: DateTime<Utc>,
    // ---- 最近一次审核（无审核记录时为空） ----
    pub review_round: Option<i32>,
    pub review_verdict: Option<String>,
    pub review_comment: Option<String>,
    pub reviewer_name: Option<String>,
    pub reviewed_at: Option<DateTime<Utc>>,
}

/// 简历列表过滤。
#[derive(Debug, Clone, Default)]
pub struct ResumeFilter {
    /// 学生姓名 / 学号 / 简历标题模糊搜索
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// 简历看板统计。
#[derive(Debug, Clone, Default)]
pub struct ResumeStats {
    pub total: i64,
    pub pending: i64,
    pub approved: i64,
    pub needs_revision: i64,
    pub draft: i64,
}

/// 审核结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewVerdict {
    Approved,
    NeedsRevision,
}

impl ReviewVerdict {
    /// 映射到 `resume_reviews.verdict` 与 `resumes.status` 的取值。
    pub fn as_str(self) -> &'static str {
        match self {
            ReviewVerdict::Approved => "approved",
            ReviewVerdict::NeedsRevision => "needs_revision",
        }
    }

    /// 从请求字符串解析；非法值返回 None。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "approved" => Some(ReviewVerdict::Approved),
            "needs_revision" | "rejected" => Some(ReviewVerdict::NeedsRevision),
            _ => None,
        }
    }
}

/// 上传原件存档记录（`files` 表，sha256 + purpose 去重）。
#[derive(Debug, Clone)]
pub struct FileRecord {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    /// storage 卷内的相对 key（服务端生成，含 sha256 目录）。
    pub storage_key: String,
}

/// 简历仓储端口。
#[async_trait::async_trait]
pub trait ResumeRepo: Send + Sync {
    async fn list(&self, filter: &ResumeFilter) -> RepoResult<Vec<ResumeRecord>>;
    async fn count(&self, filter: &ResumeFilter) -> RepoResult<i64>;
    async fn find(&self, id: Uuid) -> RepoResult<Option<ResumeRecord>>;
    /// 存上传原件元数据（`files` 表）；同 `sha256 + purpose` 去重复用既有行。
    #[allow(clippy::too_many_arguments)]
    async fn store_file_meta(
        &self,
        sha256: &str,
        purpose: &str,
        original_name: &str,
        mime_type: &str,
        size_bytes: i64,
        storage_key: &str,
        uploaded_by: Uuid,
    ) -> RepoResult<Uuid>;
    /// 按简历 id 查原件元数据（`resumes.file_id → files`，下载回源用）。
    async fn find_resume_file(&self, resume_id: Uuid) -> RepoResult<Option<FileRecord>>;
    /// 审核：仅 `pending` 可审，事务内追加批注并流转状态。
    ///
    /// - 简历不存在 → `NotFound`
    /// - 当前状态不是 `pending` → `Conflict`（避免重复审核覆盖历史结论）
    async fn review(
        &self,
        id: Uuid,
        reviewer_id: Uuid,
        verdict: ReviewVerdict,
        comment: &str,
    ) -> RepoResult<()>;
    async fn stats(&self) -> RepoResult<ResumeStats>;
    /// 某简历的全部审核记录（按 round 升序），供详情页展示审核链。
    async fn reviews_of(&self, id: Uuid) -> RepoResult<Vec<ReviewEntry>>;

    // ---- 学生端：按 student_id 隔离，防越权 ----

    /// 学生查看自己的简历列表（按更新时间倒序）。
    async fn list_by_student(&self, student_id: Uuid) -> RepoResult<Vec<ResumeRecord>>;
    /// 学生查看自己的简历详情（同时校验归属，非本人返回 None）。
    async fn find_owned(&self, id: Uuid, student_id: Uuid) -> RepoResult<Option<ResumeRecord>>;

    /// 学生上传简历文件，创建 source='upload' 的简历记录。
    async fn create_uploaded(
        &self,
        student_id: Uuid,
        title: &str,
        file_id: Option<Uuid>,
        content: Value,
    ) -> RepoResult<ResumeRecord>;

    /// 学生创建在线简历（draft 状态）。
    async fn create_online(
        &self,
        student_id: Uuid,
        title: &str,
        content: Value,
    ) -> RepoResult<ResumeRecord>;

    /// 学生更新简历标题和正文。
    async fn update_content(
        &self,
        id: Uuid,
        student_id: Uuid,
        title: &str,
        content: Value,
    ) -> RepoResult<ResumeRecord>;

    /// 学生设默认简历（同学生其他简历自动取消默认）。
    async fn set_primary(&self, id: Uuid, student_id: Uuid) -> RepoResult<()>;

    /// 学生删除自己的简历（级联删除审核记录）。
    async fn delete_owned(&self, id: Uuid, student_id: Uuid) -> RepoResult<()>;

    /// 学生提交审核（draft → pending）。
    async fn submit(&self, id: Uuid, student_id: Uuid) -> RepoResult<ResumeRecord>;
}

/// 审核记录条目。
#[derive(Debug, Clone)]
pub struct ReviewEntry {
    pub round: i32,
    pub verdict: String,
    pub comment: String,
    pub reviewer_name: String,
    pub created_at: DateTime<Utc>,
}

/// 允许的简历状态。
pub const RESUME_STATUSES: [&str; 4] = ["draft", "pending", "approved", "needs_revision"];

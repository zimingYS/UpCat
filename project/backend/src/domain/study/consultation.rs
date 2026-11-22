//! 师生站内咨询领域模型与仓储端口。
//!
//! 与 AI 助手会话（`domain::chat`）是两套独立模型：
//! - `chat_sessions`：用户 ↔ 模型，消息带 citations / tokens；
//! - `consultations`：学生 ↔ 教师，纯文本、有已读水位与会话状态。
//!
//! 权限铁律：查询与写入恒以「会话参与者」为边界，`actor` 必须是
//! `student_id` 或 `teacher_id` 之一，越权一律按「不存在」处理（不泄露存在性）。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 单条咨询消息（含发送者显示名，前端直接渲染）。
#[derive(Debug, Clone, Serialize)]
pub struct ConsultationMessage {
    pub id: Uuid,
    pub consultation_id: Uuid,
    pub sender_id: Uuid,
    pub sender_name: String,
    /// 发送者头像相对路径（NULL = 未设置，前端回落到首字母）
    pub sender_avatar: Option<String>,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

/// 会话摘要（列表项）。
///
/// `unread` 是**当前请求者视角**的未读数：由仓储按已读水位聚合，
/// 因此同一行对不同参与者取值不同。
#[derive(Debug, Clone, Serialize)]
pub struct ConsultationSummary {
    pub id: Uuid,
    pub student_id: Uuid,
    pub student_name: String,
    /// 学生 / 教师头像（NULL = 未设置）
    pub student_avatar: Option<String>,
    pub teacher_id: Uuid,
    pub teacher_name: String,
    pub teacher_avatar: Option<String>,
    pub subject: String,
    pub status: String,
    pub last_message_at: DateTime<Utc>,
    pub last_message_preview: String,
    pub unread: i64,
    pub created_at: DateTime<Utc>,
    // ---- 学生档案（教师端右侧信息卡；学生本人视角也返回，便于复用同一 DTO）----
    pub student_no: Option<String>,
    pub grade: Option<String>,
    pub major: Option<String>,
    pub college: Option<String>,
    /// 最近一次非空简历审核意见，作为「咨询建议」的兜底展示。
    pub latest_review_comment: Option<String>,
}

/// 会话详情：摘要 + 消息（按时间升序）+ 对方未读数。
#[derive(Debug, Clone, Serialize)]
pub struct ConsultationDetail {
    pub session: ConsultationSummary,
    pub messages: Vec<ConsultationMessage>,
    /// 对方在该会话的未读数：即「我发出、对方尚未读」的条数。
    /// 发送消息前用它判断是否需要补站内通知（为 0 说明对方已读完）。
    pub peer_unread: i64,
}

/// 学生可选的咨询教师。
#[derive(Debug, Clone, Serialize)]
pub struct TeacherOption {
    pub id: Uuid,
    pub name: String,
    /// 最近发布职位所属公司，仅作辨识用的辅助信息。
    pub college: Option<String>,
    pub avatar_url: Option<String>,
    /// 是否是当前学生的指导老师（前端置顶分组用）
    pub is_advisor: bool,
}

/// 咨询仓储端口。
#[async_trait]
pub trait ConsultationRepo: Send + Sync {
    /// 当前用户参与的全部会话（学生按 `student_id`、教师按 `teacher_id`），按最后消息倒序。
    async fn list(&self, me: Uuid) -> RepoResult<Vec<ConsultationSummary>>;
    /// 按 id 取会话；非参与者返回 `None`。
    async fn find(&self, id: Uuid, me: Uuid) -> RepoResult<Option<ConsultationSummary>>;
    /// 对方在该会话的未读数（「我发出、对方尚未读」的条数）。
    async fn peer_unread(&self, id: Uuid, me: Uuid) -> RepoResult<i64>;
    /// 最近 `limit` 条消息，返回时按时间**升序**（前端直接正序渲染）。
    async fn messages(&self, id: Uuid, limit: i64) -> RepoResult<Vec<ConsultationMessage>>;
    /// 查找一对师生进行中的会话，用于「重复发起」时复用。
    async fn find_open(&self, student_id: Uuid, teacher_id: Uuid) -> RepoResult<Option<Uuid>>;
    /// 新建会话；教师不存在或不是教师角色时返回 `RepoError::NotFound`。
    async fn create(&self, student_id: Uuid, teacher_id: Uuid, subject: &str) -> RepoResult<Uuid>;
    /// 追加消息并推进会话最后消息、刷新发送者已读水位（单语句原子完成）。
    async fn append(
        &self,
        id: Uuid,
        sender_id: Uuid,
        body: &str,
    ) -> RepoResult<ConsultationMessage>;
    /// 推进当前用户的已读水位（读水位只前进不回退）。
    async fn touch_read(&self, id: Uuid, me: Uuid) -> RepoResult<()>;
    /// 关闭会话；返回是否真的由 open 变为 closed。
    async fn close(&self, id: Uuid, me: Uuid) -> RepoResult<bool>;
    /// 可咨询教师列表（`users.role='teacher'` 且启用）。
    async fn teachers(&self, me: Uuid) -> RepoResult<Vec<TeacherOption>>;
}

/// 消息正文长度上限（与迁移里的 CHECK 保持一致）。
pub const MAX_MESSAGE_CHARS: usize = 2000;
/// 会话主题长度上限。
pub const MAX_SUBJECT_CHARS: usize = 60;
/// 详情页一次返回的消息条数上限。
pub const MAX_MESSAGE_PAGE: i64 = 200;
/// 会话列表一次返回的条数上限（会话量级小，不做分页）。
pub const MAX_SESSION_LIST: i64 = 100;

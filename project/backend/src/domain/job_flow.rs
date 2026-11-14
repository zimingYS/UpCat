//! 招聘流转领域模型：投递（applications）/ 面试（interviews）/ Offer（offers）。
//!
//! 表结构来自迁移 0010/0011；此前只有表没有 API，本模块补齐管理端只读
//! 与投递状态推进能力。状态机契约见 docs/contract/03-状态机契约.md §4。

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 投递状态全集（含终态）。管理端只允许向前推进或终态裁决。
pub const APPLICATION_STATUSES: [&str; 7] = [
    "submitted",
    "screening",
    "interview",
    "offer",
    "accepted",
    "rejected",
    "withdrawn",
];

/// 投递记录（管理端列表：职位 + 学生 + 简历 + 状态）。
#[derive(Debug, Clone)]
pub struct ApplicationRecord {
    pub id: Uuid,
    pub job_id: Uuid,
    pub job_title: String,
    pub company: String,
    /// 公司头像地址（同公司共享，学生端投递卡片展示）。
    pub company_logo: Option<String>,
    pub student_id: Uuid,
    pub student_name: String,
    pub student_no: Option<String>,
    pub major: Option<String>,
    /// 投递时使用的简历标题；无简历投递为 None。
    pub resume_title: Option<String>,
    /// `submitted / screening / interview / offer / accepted / rejected / withdrawn`
    pub status: String,
    pub cover_letter: Option<String>,
    /// 最近一次推进的备注（application_events 最新 payload）。
    pub last_remark: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Offer 记录（管理端「面试与 Offer」页签）。
#[derive(Debug, Clone)]
pub struct OfferRecord {
    pub id: Uuid,
    pub application_id: Uuid,
    pub job_title: String,
    pub company: String,
    /// 公司头像地址。
    pub company_logo: Option<String>,
    pub student_name: String,
    pub position: Option<String>,
    pub salary: Option<String>,
    /// `issued / accepted / rejected / expired`
    pub status: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub responded_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// 面试安排记录（管理端「面试与 Offer」页签）。
#[derive(Debug, Clone)]
pub struct InterviewRecord {
    pub id: Uuid,
    pub application_id: Uuid,
    pub job_title: String,
    pub company: String,
    /// 公司头像地址。
    pub company_logo: Option<String>,
    pub student_name: String,
    pub round: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
    /// `onsite / online`
    pub mode: Option<String>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    /// `scheduled / confirmed / completed / cancelled / no_show …`
    pub status: String,
    /// 学生提交的改期 / 无法参加原因（NULL = 无待处理申请）。
    pub reschedule_note: Option<String>,
    /// 改期申请提交时间。
    pub reschedule_requested_at: Option<DateTime<Utc>>,
}

/// 投递流转汇总（管理端页签角标）。
#[derive(Debug, Clone, Default)]
pub struct FlowSummary {
    /// 待筛选（submitted）
    pub submitted: i64,
    /// 筛选中（screening）
    pub screening: i64,
    /// 面试中（interview）
    pub interview: i64,
    /// 已发 Offer（offer）
    pub offer: i64,
    /// 已接受（accepted，签约）
    pub accepted: i64,
    /// 已拒绝（rejected）
    pub rejected: i64,
    /// 学生主动撤回（withdrawn）
    pub withdrawn: i64,
}

/// 学生投递命令。
#[derive(Debug, Clone)]
pub struct NewApplication {
    pub job_id: Uuid,
    /// 投递使用的简历；可选（历史兼容允许无简历投递）。
    pub resume_id: Option<Uuid>,
    pub cover_letter: Option<String>,
}

/// 招聘流转仓储端口（只读列表 + 投递状态推进）。
#[async_trait::async_trait]
pub trait JobFlowRepo: Send + Sync {
    /// 投递列表（按职位 / 状态 / 关键词过滤，更新时间倒序），返回 `(items, total)`。
    ///
    /// `publisher_id` 为 `Some` 时只返回该教师发布职位的投递（教师端数据隔离），
    /// 管理员传 `None` 看全站。
    async fn list_applications(
        &self,
        job_id: Option<Uuid>,
        status: Option<String>,
        keyword: Option<String>,
        publisher_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> RepoResult<(Vec<ApplicationRecord>, i64)>;

    /// 推进投递状态：更新主表 + 落一条 application_events；返回
    /// `(student_id, job_title, old_status)` 供发通知，投递不存在返回 None。
    ///
    /// `publisher_id` 为 `Some` 时要求投递所属职位由该教师发布（教师端数据隔离）。
    async fn set_application_status(
        &self,
        id: Uuid,
        status: &str,
        operator_id: Uuid,
        publisher_id: Option<Uuid>,
        remark: Option<&str>,
    ) -> RepoResult<Option<(Uuid, String, String)>>;

    /// Offer 列表（时间倒序，限最近 `limit` 条）；`publisher_id` 同投递列表的隔离语义。
    async fn list_offers(
        &self,
        publisher_id: Option<Uuid>,
        limit: i64,
    ) -> RepoResult<Vec<OfferRecord>>;

    /// 面试安排列表（时间倒序，限最近 `limit` 条）；`publisher_id` 同上。
    async fn list_interviews(
        &self,
        publisher_id: Option<Uuid>,
        limit: i64,
    ) -> RepoResult<Vec<InterviewRecord>>;

    /// 投递状态分布汇总；`publisher_id` 同上。
    async fn flow_summary(&self, publisher_id: Option<Uuid>) -> RepoResult<FlowSummary>;

    /// 学生投递：校验职位已发布后写入 `submitted` 投递 + 首条事件；
    /// 职位不存在 / 未发布返回 NotFound，重复投递（活跃唯一索引）返回 Conflict。
    async fn create_application(
        &self,
        student_id: Uuid,
        input: &NewApplication,
    ) -> RepoResult<Uuid>;

    /// 学生本人的投递列表（更新时间倒序，含最近一条事件备注）。
    async fn list_applications_by_student(
        &self,
        student_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<ApplicationRecord>>;

    /// 学生本人的面试安排（面试时间倒序）。
    async fn list_interviews_by_student(
        &self,
        student_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<InterviewRecord>>;

    /// 学生本人的 Offer 列表（创建时间倒序）。
    async fn list_offers_by_student(
        &self,
        student_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<OfferRecord>>;

    /// 学生确认参加自己的面试（仅 `scheduled` → `confirmed`）；未命中返回 false。
    async fn confirm_interview(&self, id: Uuid, student_id: Uuid) -> RepoResult<bool>;

    /// 学生撤回自己的投递：仅 `submitted / screening` 可撤回，置为 `withdrawn` 并落一条事件；
    /// 未命中（不存在 / 非本人 / 阶段不允许）返回 false。
    async fn withdraw_application(&self, id: Uuid, student_id: Uuid) -> RepoResult<bool>;

    /// 学生提交面试改期 / 无法参加申请（仅 `scheduled / confirmed` 可提交）；
    /// 返回 `(company, job_title)` 供通知教师，未命中返回 None。
    async fn request_interview_reschedule(
        &self,
        id: Uuid,
        student_id: Uuid,
        note: &str,
    ) -> RepoResult<Option<(String, String)>>;

    /// 教师 / 管理员处理面试改期申请。
    ///
    /// `action = reschedule` 时更新面试时间（`scheduled_at`）并清空申请、状态回到 `scheduled`；
    /// `action = keep` 时维持原时间、仅清空申请。`publisher_id` 为 `Some` 时要求面试所属职位
    /// 由该教师发布。返回 `(student_id, company, job_title, scheduled_at)` 供通知学生。
    async fn resolve_interview_reschedule(
        &self,
        id: Uuid,
        publisher_id: Option<Uuid>,
        action: &str,
        scheduled_at: Option<DateTime<Utc>>,
        note: Option<&str>,
    ) -> RepoResult<Option<(Uuid, String, String, Option<DateTime<Utc>>)>>;

    /// 学生答复自己的 Offer（仅 `issued` → `accepted` / `rejected`，记录答复时间）；
    /// 未命中返回 false。
    async fn respond_offer(&self, id: Uuid, student_id: Uuid, accept: bool) -> RepoResult<bool>;
}

//! 招聘流转用例编排（教师 / 管理员）：投递列表、状态推进、面试与 Offer 处理。
//!
//! 数据范围按角色自动收窄：管理员看全站，教师只看本人发布职位的投递与面试。

use chrono::{DateTime, Utc};
use std::sync::Arc;
use uuid::Uuid;

use crate::domain::job_flow::{
    ApplicationRecord, FlowSummary, InterviewRecord, JobFlowRepo, NewApplication, OfferRecord,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct JobFlowService {
    repo: Arc<dyn JobFlowRepo>,
}

impl JobFlowService {
    pub fn new(repo: Arc<dyn JobFlowRepo>) -> Self {
        Self { repo }
    }

    /// 投递列表（返回 `items` 与筛选后总数）。
    pub async fn list_applications(
        &self,
        actor: &CurrentUser,
        job_id: Option<Uuid>,
        status: Option<String>,
        keyword: Option<String>,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<ApplicationRecord>, i64), AppError> {
        Self::require_staff(actor)?;
        let page = page.max(1);
        let page_size = page_size.clamp(1, 100);
        self.repo
            .list_applications(
                job_id,
                status.filter(|s| !s.trim().is_empty()),
                keyword.filter(|k| !k.trim().is_empty()),
                Self::publisher_scope(actor),
                i64::from(page_size),
                i64::from(page.saturating_sub(1)) * i64::from(page_size),
            )
            .await
            .map_err(map_repo_error)
    }

    /// 就业指导老师与管理员都能查看流转汇总（只读；推进状态仍仅限管理员）。
    /// 数据范围：管理员看全站（None），教师只看本人发布职位（Some(user_id)）。
    fn publisher_scope(actor: &CurrentUser) -> Option<Uuid> {
        if actor.is_admin() {
            None
        } else {
            Some(actor.user_id)
        }
    }

    fn require_staff(actor: &CurrentUser) -> Result<(), AppError> {
        if actor.is_admin() || actor.is_teacher() {
            Ok(())
        } else {
            Err(AppError::forbidden("仅教师或管理员可查看投递流转"))
        }
    }

    /// 推进投递状态；返回 `(student_id, job_title, old_status)` 供发通知。
    pub async fn set_application_status(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        status: &str,
        remark: Option<String>,
    ) -> Result<(Uuid, String, String), AppError> {
        Self::require_staff(actor)?;
        if !crate::domain::job_flow::APPLICATION_STATUSES.contains(&status) {
            return Err(AppError::validation(
                "投递状态只允许 submitted / screening / interview / offer / accepted / rejected / withdrawn",
            ));
        }
        if matches!(status, "submitted" | "withdrawn") {
            return Err(AppError::validation(
                "submitted / withdrawn 不是可推进的目标状态",
            ));
        }
        self.repo
            .set_application_status(
                id,
                status,
                actor.user_id,
                Self::publisher_scope(actor),
                remark.as_deref(),
            )
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("投递记录不存在或不属于你发布的职位"))
    }

    pub async fn list_offers(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<OfferRecord>, AppError> {
        Self::require_staff(actor)?;
        self.repo
            .list_offers(Self::publisher_scope(actor), i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    pub async fn list_interviews(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<InterviewRecord>, AppError> {
        Self::require_staff(actor)?;
        self.repo
            .list_interviews(Self::publisher_scope(actor), i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    pub async fn flow_summary(&self, actor: &CurrentUser) -> Result<FlowSummary, AppError> {
        Self::require_staff(actor)?;
        self.repo
            .flow_summary(Self::publisher_scope(actor))
            .await
            .map_err(map_repo_error)
    }

    /// 学生投递职位（仅学生本人；仅已发布职位；活跃唯一索引防重复）。
    pub async fn apply(
        &self,
        actor: &CurrentUser,
        input: NewApplication,
    ) -> Result<Uuid, AppError> {
        if !actor.is_student() {
            return Err(AppError::forbidden("仅学生可投递职位"));
        }
        // `applications.resume_id` 在库中为 NOT NULL，没有简历时直接给出可读提示，
        // 避免把数据库约束错误暴露成 500（任何入口都不该走到这里）。
        if input.resume_id.is_none() {
            return Err(AppError::business_rule_violation(
                "请先在「我的简历」中创建或上传一份简历，再进行投递",
            ));
        }
        let id = self
            .repo
            .create_application(actor.user_id, &input)
            .await
            .map_err(map_repo_error)?;
        Ok(id)
    }

    // ---------------- 学生端（本人视角） ----------------

    fn require_student(actor: &CurrentUser) -> Result<(), AppError> {
        if actor.is_student() {
            Ok(())
        } else {
            Err(AppError::forbidden("仅学生可访问本人求职进展"))
        }
    }

    /// 学生本人的投递列表（含最近一条推进备注）。
    pub async fn my_applications(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<ApplicationRecord>, AppError> {
        Self::require_student(actor)?;
        self.repo
            .list_applications_by_student(actor.user_id, i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    /// 学生本人的面试安排。
    pub async fn my_interviews(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<InterviewRecord>, AppError> {
        Self::require_student(actor)?;
        self.repo
            .list_interviews_by_student(actor.user_id, i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    /// 学生确认参加自己的面试（仅待确认 scheduled → confirmed）。
    pub async fn confirm_interview(
        &self,
        actor: &CurrentUser,
        interview_id: Uuid,
    ) -> Result<(), AppError> {
        Self::require_student(actor)?;
        let ok = self
            .repo
            .confirm_interview(interview_id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if !ok {
            return Err(AppError::not_found(
                "面试不存在、不属于你或当前状态不可确认",
            ));
        }
        Ok(())
    }

    /// 学生撤回投递（仅 submitted / screening；记录保留，状态置 withdrawn）。
    pub async fn withdraw_application(
        &self,
        actor: &CurrentUser,
        application_id: Uuid,
    ) -> Result<(), AppError> {
        Self::require_student(actor)?;
        let ok = self
            .repo
            .withdraw_application(application_id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if !ok {
            return Err(AppError::validation(
                "该投递已进入面试或已结束，无法撤回；如需退出请联系就业指导老师",
            ));
        }
        Ok(())
    }

    /// 学生提交面试改期 / 无法参加申请（仅 scheduled / confirmed）。
    pub async fn request_interview_reschedule(
        &self,
        actor: &CurrentUser,
        interview_id: Uuid,
        note: &str,
    ) -> Result<Option<(String, String)>, AppError> {
        Self::require_student(actor)?;
        let note = note.trim();
        if note.is_empty() {
            return Err(AppError::validation("请填写改期原因，方便老师协调"));
        }
        if note.chars().count() > 200 {
            return Err(AppError::validation("改期原因最多 200 字"));
        }
        let hit = self
            .repo
            .request_interview_reschedule(interview_id, actor.user_id, note)
            .await
            .map_err(map_repo_error)?;
        if hit.is_none() {
            return Err(AppError::validation(
                "该面试已结束或状态不可申请改期，请直接联系就业指导老师",
            ));
        }
        Ok(hit)
    }

    /// 教师 / 管理员处理学生的面试改期申请。
    ///
    /// `action` 为 `reschedule`（改到新时间）或 `keep`（维持原时间、仅驳回申请）。
    /// 返回 `(student_id, company, job_title, scheduled_at)` 供通知学生；未命中返回 None。
    pub async fn resolve_interview_reschedule(
        &self,
        actor: &CurrentUser,
        interview_id: Uuid,
        action: &str,
        scheduled_at: Option<DateTime<Utc>>,
        note: Option<&str>,
    ) -> Result<Option<(Uuid, String, String, Option<DateTime<Utc>>)>, AppError> {
        Self::require_staff(actor)?;
        if action != "reschedule" && action != "keep" {
            return Err(AppError::validation("处理方式不合法"));
        }
        if action == "reschedule" {
            let at = scheduled_at.ok_or_else(|| AppError::validation("请选择新的面试时间"))?;
            if at <= Utc::now() {
                return Err(AppError::validation("新的面试时间需晚于当前时间"));
            }
        }
        let note = note.map(str::trim).filter(|n| !n.is_empty());
        if let Some(n) = note
            && n.chars().count() > 200
        {
            return Err(AppError::validation("回复说明最多 200 字"));
        }
        self.repo
            .resolve_interview_reschedule(
                interview_id,
                Self::publisher_scope(actor),
                action,
                scheduled_at,
                note,
            )
            .await
            .map_err(map_repo_error)
    }

    /// 学生本人的 Offer 列表。
    pub async fn my_offers(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<OfferRecord>, AppError> {
        Self::require_student(actor)?;
        self.repo
            .list_offers_by_student(actor.user_id, i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    /// 学生答复自己的 Offer（接受 / 拒绝，仅待答复 issued）。
    pub async fn respond_offer(
        &self,
        actor: &CurrentUser,
        offer_id: Uuid,
        accept: bool,
    ) -> Result<(), AppError> {
        Self::require_student(actor)?;
        let ok = self
            .repo
            .respond_offer(offer_id, actor.user_id, accept)
            .await
            .map_err(map_repo_error)?;
        if !ok {
            return Err(AppError::not_found("Offer 不存在、不属于你或已答复"));
        }
        Ok(())
    }
}

fn map_repo_error(err: crate::domain::ports::RepoError) -> AppError {
    match err {
        crate::domain::ports::RepoError::Unavailable => {
            AppError::service_unavailable("数据库不可用")
        }
        crate::domain::ports::RepoError::Conflict => {
            AppError::business_rule_violation("已投递过该职位，请勿重复投递")
        }
        crate::domain::ports::RepoError::NotFound => AppError::not_found("职位不存在或未开放投递"),
        crate::domain::ports::RepoError::Database(detail) => {
            tracing::error!(error = %detail, "job flow database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

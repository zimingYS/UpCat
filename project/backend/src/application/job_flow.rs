//! 招聘流转用例编排（仅管理员）：投递列表、状态推进、面试与 Offer 列表。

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
        require_admin(actor)?;
        let page = page.max(1);
        let page_size = page_size.clamp(1, 100);
        self.repo
            .list_applications(
                job_id,
                status.filter(|s| !s.trim().is_empty()),
                keyword.filter(|k| !k.trim().is_empty()),
                i64::from(page_size),
                i64::from(page.saturating_sub(1)) * i64::from(page_size),
            )
            .await
            .map_err(map_repo_error)
    }

    /// 推进投递状态；返回 `(student_id, job_title, old_status)` 供发通知。
    pub async fn set_application_status(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        status: &str,
        remark: Option<String>,
    ) -> Result<(Uuid, String, String), AppError> {
        require_admin(actor)?;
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
            .set_application_status(id, status, actor.user_id, remark.as_deref())
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("投递记录不存在"))
    }

    pub async fn list_offers(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<OfferRecord>, AppError> {
        require_admin(actor)?;
        self.repo
            .list_offers(i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    pub async fn list_interviews(
        &self,
        actor: &CurrentUser,
        limit: u32,
    ) -> Result<Vec<InterviewRecord>, AppError> {
        require_admin(actor)?;
        self.repo
            .list_interviews(i64::from(limit.clamp(1, 200)))
            .await
            .map_err(map_repo_error)
    }

    pub async fn flow_summary(&self, actor: &CurrentUser) -> Result<FlowSummary, AppError> {
        require_admin(actor)?;
        self.repo.flow_summary().await.map_err(map_repo_error)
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
        let id = self
            .repo
            .create_application(actor.user_id, &input)
            .await
            .map_err(map_repo_error)?;
        Ok(id)
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "job flow operation denied");
        Err(AppError::forbidden("仅管理员可管理招聘流转"))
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

//! 毕业去向用例：学生登记/更新，教师确认/退回。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::destination::{
    CareerOutcome, DestinationItem, DestinationRepo, DestinationSummary, OUTCOME_KINDS,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct DestinationService {
    repo: Arc<dyn DestinationRepo>,
}

impl DestinationService {
    pub fn new(repo: Arc<dyn DestinationRepo>) -> Self {
        Self { repo }
    }

    /// 学生自己的去向记录。
    pub async fn my_outcome(&self, student_id: Uuid) -> Result<Option<CareerOutcome>, AppError> {
        self.repo.get_outcome(student_id).await.map_err(map_repo)
    }

    /// 学生登记/更新去向（每次提交重置为待确认）。
    pub async fn upsert(
        &self,
        student_id: Uuid,
        kind: &str,
        institution_id: Option<Uuid>,
        company: Option<&str>,
        position: Option<&str>,
    ) -> Result<CareerOutcome, AppError> {
        let kind = kind.trim();
        if !OUTCOME_KINDS.contains(&kind) {
            return Err(AppError::validation("去向类型不合法"));
        }
        let company = company.map(str::trim).filter(|s| !s.is_empty());
        let position = position.map(str::trim).filter(|s| !s.is_empty());
        if kind != "further_study" {
            if company.is_none() {
                return Err(AppError::validation("就业/求职去向需填写单位名称"));
            }
            if company.map(|s| s.chars().count()).unwrap_or(0) > 120 {
                return Err(AppError::validation("单位名称不能超过 120 字"));
            }
            if position.map(|s| s.chars().count()).unwrap_or(0) > 120 {
                return Err(AppError::validation("岗位名称不能超过 120 字"));
            }
        }
        self.repo
            .upsert_outcome(student_id, kind, institution_id, company, position)
            .await
            .map_err(map_repo)
    }

    /// 教师端去向列表（教师/管理员可看）。
    pub async fn teacher_list(
        &self,
        actor: &CurrentUser,
    ) -> Result<(Vec<DestinationItem>, DestinationSummary), AppError> {
        require_teacher(actor)?;
        let items = self.repo.list_for_teacher().await.map_err(map_repo)?;
        let summary = self.repo.summary().await.map_err(map_repo)?;
        Ok((items, summary))
    }

    /// 教师确认/退回。
    pub async fn review(
        &self,
        actor: &CurrentUser,
        student_id: Uuid,
        action: &str,
        reason: Option<&str>,
    ) -> Result<CareerOutcome, AppError> {
        require_teacher(actor)?;
        let action = action.trim();
        if !matches!(action, "confirm" | "reject") {
            return Err(AppError::validation("操作只支持 confirm 或 reject"));
        }
        if action == "reject" {
            let reason = reason.map(str::trim).filter(|s| !s.is_empty());
            if reason.is_none() {
                return Err(AppError::validation("退回时需填写原因"));
            }
            if reason.map(|s| s.chars().count()).unwrap_or(0) > 200 {
                return Err(AppError::validation("退回原因不能超过 200 字"));
            }
        }
        self.repo
            .review(student_id, action, actor.user_id, reason)
            .await
            .map_err(map_repo)
    }
}

fn require_teacher(actor: &CurrentUser) -> Result<(), AppError> {
    let roles = actor.role_names();
    if roles.iter().any(|r| *r == "teacher" || *r == "admin") {
        Ok(())
    } else {
        Err(AppError::forbidden("仅教师或管理员可以操作毕业去向"))
    }
}

fn map_repo(err: crate::domain::ports::RepoError) -> AppError {
    match err {
        crate::domain::ports::RepoError::Unavailable => {
            AppError::service_unavailable("数据库不可用")
        }
        crate::domain::ports::RepoError::Conflict => {
            AppError::business_rule_violation("记录冲突，请刷新后重试")
        }
        crate::domain::ports::RepoError::NotFound => AppError::not_found("去向记录不存在"),
        crate::domain::ports::RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

//! 简历审核用例编排（管理端 + 教师端）。
//!
//! 权限：列表 / 详情 / 统计 / 审核仅管理员或教师；
//! 审核结论只允许 `approved` / `needs_revision`，且只对 `pending` 生效。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::resume::{
    ResumeFilter, ResumeRecord, ResumeRepo, ResumeStats, ReviewEntry, ReviewVerdict,
    RESUME_STATUSES,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 审核备注长度上限（超出直接拒绝，避免往库里塞长文本）。
const MAX_COMMENT_CHARS: usize = 500;

pub struct ResumeService {
    repo: Arc<dyn ResumeRepo>,
}

impl ResumeService {
    pub fn new(repo: Arc<dyn ResumeRepo>) -> Self {
        Self { repo }
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: ResumeFilter,
    ) -> Result<(Vec<ResumeRecord>, i64), AppError> {
        require_admin_or_teacher(actor)?;
        if let Some(status) = filter.status.as_deref()
            && !RESUME_STATUSES.contains(&status)
        {
            return Err(AppError::validation(
                "简历状态只允许 draft / pending / approved / needs_revision",
            ));
        }
        let items = self.repo.list(&filter).await.map_err(map_repo_error)?;
        let total = self.repo.count(&filter).await.map_err(map_repo_error)?;
        Ok((items, total))
    }

    pub async fn get(&self, actor: &CurrentUser, id: Uuid) -> Result<ResumeRecord, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("简历不存在"))
    }

    /// 审核记录（按轮次升序），详情页展示审核链。
    pub async fn reviews(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<Vec<ReviewEntry>, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo.reviews_of(id).await.map_err(map_repo_error)
    }

    /// 审核：通过 / 退回。只有 `pending` 可审，重复审核返回 409。
    pub async fn review(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        verdict: &str,
        comment: &str,
    ) -> Result<(), AppError> {
        require_admin_or_teacher(actor)?;
        let verdict = ReviewVerdict::parse(verdict)
            .ok_or_else(|| AppError::validation("审核结论只允许 approved / needs_revision"))?;
        let comment = comment.trim();
        if comment.chars().count() > MAX_COMMENT_CHARS {
            return Err(AppError::validation(format!(
                "审核意见不能超过 {MAX_COMMENT_CHARS} 字"
            )));
        }
        // 退回必须说明原因，否则学生无从修改。
        if verdict == ReviewVerdict::NeedsRevision && comment.is_empty() {
            return Err(AppError::validation("退回简历时必须填写修改意见"));
        }
        self.repo
            .review(id, actor.user_id, verdict, comment)
            .await
            .map_err(map_repo_error)
    }

    pub async fn stats(&self, actor: &CurrentUser) -> Result<ResumeStats, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo.stats().await.map_err(map_repo_error)
    }
}

fn require_admin_or_teacher(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() || actor.is_teacher() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "resume operation denied");
        Err(AppError::forbidden("仅管理员或教师可审核简历"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 仓储用 Conflict 表达「状态不是 pending」，这里给出可读提示。
        RepoError::Conflict => AppError::business_rule_violation("该简历当前状态不可审核，请刷新列表"),
        RepoError::NotFound => AppError::not_found("简历不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "resume database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

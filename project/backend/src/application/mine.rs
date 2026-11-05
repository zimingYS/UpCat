//! 我的申请用例编排：列表、详情（含流程历史）。
//!
//! 分层职责：本层只做取数、**归属隔离**与错误映射；不实现 HTTP 细节。
//! 归属恒以 `actor.user_id` 为 `applicant_id`，**绝不**信任请求参数中的身份字段。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::mine::{ApplicationDetail, ApplicationItem, ApplicationRepo, ProcessNode};
use crate::domain::ports::RepoError;
use crate::domain::repair::{Page, PageResult};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 我的申请服务（用例编排）。
pub struct MineService {
    applications: Arc<dyn ApplicationRepo>,
}

impl MineService {
    pub fn new(applications: Arc<dyn ApplicationRepo>) -> Self {
        Self { applications }
    }

    /// 本人申请列表（恒以 `applicant_id = actor.user_id` 过滤）。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        status: Option<String>,
        page: Page,
    ) -> Result<PageResult<ApplicationItem>, AppError> {
        self.applications
            .list_by_applicant(actor.user_id, status, page)
            .await
            .map_err(map_repo_error)
    }

    /// 申请详情 + 流程历史；不存在或不归属本人 → 404（不泄露存在性）。
    pub async fn get(
        &self,
        id: Uuid,
        actor: &CurrentUser,
    ) -> Result<(ApplicationDetail, Vec<ProcessNode>), AppError> {
        let detail = self
            .applications
            .find_detail(id, actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("申请不存在"))?;
        let history = self
            .applications
            .list_events(id)
            .await
            .map_err(map_repo_error)?;
        Ok((detail, history))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 只读聚合不期望唯一冲突，出现即视为内部异常（不泄露细节）。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "mine repo failed");
            AppError::internal("服务内部错误")
        }
    }
}
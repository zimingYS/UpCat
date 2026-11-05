//! 办事大厅用例编排：按当前用户所属学校查询分类与事项。
//!
//! 规则：
//! - 学校范围只取自认证上下文（`actor.school_id`），不读取请求参数中的身份字段。
//! - `school_id` 为 `None` 时直接返回空数组（无学校归属则无可见内容），不视为错误。
//! - 数据库不可用等错误原样透传，绝不伪装成空数据（否则前端会把故障当正常）。

use std::sync::Arc;

use crate::domain::hall::{HallCategory, HallItem, HallRepo};
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 办事大厅服务。
pub struct HallService {
    repo: Arc<dyn HallRepo>,
}

impl HallService {
    pub fn new(repo: Arc<dyn HallRepo>) -> Self {
        Self { repo }
    }

    /// 取当前用户学校的办事分类；无学校归属返回空数组。
    pub async fn list_categories(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<HallCategory>, AppError> {
        let Some(school_id) = actor.school_id else {
            return Ok(Vec::new());
        };
        self.repo
            .list_categories(school_id)
            .await
            .map_err(map_repo_error)
    }

    /// 取当前用户学校的启用办事事项；无学校归属返回空数组。
    pub async fn list_items(
        &self,
        actor: &CurrentUser,
        category: Option<&str>,
        keyword: Option<&str>,
    ) -> Result<Vec<HallItem>, AppError> {
        let Some(school_id) = actor.school_id else {
            return Ok(Vec::new());
        };
        self.repo
            .list_items(school_id, category, keyword)
            .await
            .map_err(map_repo_error)
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("办事大厅服务暂不可用"),
        // 只读查询不期望唯一冲突，出现即视为内部异常（不泄露细节）。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "hall repo error");
            AppError::internal("服务内部错误")
        }
    }
}
//! 个人历史用例编排：按当前用户身份查询对话历史与反馈记录。
//!
//! 规则：
//! - 身份只取自认证上下文（`actor.user_id`），不读取请求参数中的身份字段。
//! - 仅按 `user_id` 隔离，不涉及学校范围。
//! - 数据库不可用等错误原样透传，绝不伪装成空数据（否则前端会把故障当正常）。

use std::sync::Arc;

use crate::domain::ports::RepoError;
use crate::domain::profile::{ChatSession, FeedbackItem, ProfileRepo};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 个人历史服务。
pub struct ProfileService {
    repo: Arc<dyn ProfileRepo>,
}

impl ProfileService {
    pub fn new(repo: Arc<dyn ProfileRepo>) -> Self {
        Self { repo }
    }

    /// 取本人对话历史。
    pub async fn list_chats(&self, actor: &CurrentUser) -> Result<Vec<ChatSession>, AppError> {
        self.repo
            .list_chats(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 取本人反馈记录。
    pub async fn list_feedbacks(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<FeedbackItem>, AppError> {
        self.repo
            .list_feedbacks(actor.user_id)
            .await
            .map_err(map_repo_error)
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("个人历史服务暂不可用"),
        // 只读查询不期望唯一冲突，出现即视为内部异常（不泄露细节）。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "profile repo error");
            AppError::internal("服务内部错误")
        }
    }
}
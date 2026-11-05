//! 待办用例编排：列表、统计、创建、完成、删除。
//!
//! 分层职责：本层只做取数与**数据隔离**（恒以 `actor.user_id` 限定），不实现 HTTP 细节，
//! 也不返回 SQLx 实体。身份一律取自认证上下文，**不信任**请求体中的 `user_id`。

use std::sync::Arc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::todo::{NewTodo, TodoItem, TodoRepo, TodoStats};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 待办服务（用例编排）。
pub struct TodoService {
    repo: Arc<dyn TodoRepo>,
}

impl TodoService {
    pub fn new(repo: Arc<dyn TodoRepo>) -> Self {
        Self { repo }
    }

    /// 当前用户的待办列表（按截止日期升序）。
    pub async fn list(&self, actor: &CurrentUser) -> Result<Vec<TodoItem>, AppError> {
        self.repo
            .list_by_user(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 当前用户的待办统计。
    pub async fn stats(&self, actor: &CurrentUser) -> Result<TodoStats, AppError> {
        self.repo
            .stats_by_user(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 创建待办（`source` 固定为 `manual`，身份取自认证上下文）。
    pub async fn create(
        &self,
        title: String,
        deadline: NaiveDate,
        actor: &CurrentUser,
    ) -> Result<TodoItem, AppError> {
        let cmd = NewTodo {
            user_id: actor.user_id,
            title,
            deadline,
        };
        self.repo.create(&cmd).await.map_err(map_repo_error)
    }

    /// 标记完成；不存在或非本人拥有 → 404（不泄露资源存在性）。
    pub async fn complete(&self, id: Uuid, actor: &CurrentUser) -> Result<(), AppError> {
        let updated = self
            .repo
            .complete(id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if updated {
            Ok(())
        } else {
            Err(AppError::not_found("待办不存在"))
        }
    }

    /// 删除；不存在或非本人拥有 → 404（不泄露资源存在性）。
    pub async fn delete(&self, id: Uuid, actor: &CurrentUser) -> Result<(), AppError> {
        let deleted = self
            .repo
            .delete(id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::not_found("待办不存在"))
        }
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 待办无幂等键，不期望唯一冲突；出现即视为内部异常（不泄露细节）。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "todo repo failed");
            AppError::internal("服务内部错误")
        }
    }
}
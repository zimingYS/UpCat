//! 通知用例编排：列表查询与标记已读。
//!
//! 分层职责：本层只做取数与**用户隔离**（`user_id` 一律取自认证上下文）；
//! 事务结果映射为统一 `AppError`，不实现 HTTP 细节。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::notification::{NotificationFilter, NotificationListResult, NotificationRepo};
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::{AppError, ErrorCode};

/// 通知服务（用例编排）。
pub struct NotificationService {
    repo: Arc<dyn NotificationRepo>,
}

impl NotificationService {
    pub fn new(repo: Arc<dyn NotificationRepo>) -> Self {
        Self { repo }
    }

    /// 查询当前用户的通知列表（恒以 `actor.user_id` 过滤）。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: NotificationFilter,
    ) -> Result<NotificationListResult, AppError> {
        self.repo
            .list_by_user(actor.user_id, &filter)
            .await
            .map_err(map_repo_error)
    }

    /// 标记单条通知已读；不存在/已读/越权 → 404（不泄露资源存在性）。
    pub async fn mark_read(&self, id: Uuid, actor: &CurrentUser) -> Result<(), AppError> {
        let updated = self
            .repo
            .mark_read(id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if updated {
            Ok(())
        } else {
            Err(AppError::not_found("通知不存在"))
        }
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "操作冲突"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}
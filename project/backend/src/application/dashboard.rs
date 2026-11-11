//! 首页聚合用例编排：单请求聚合个人信息。
//!
//! 身份与学校范围只取自认证上下文，**不读取**任何请求参数中的身份字段。

use std::sync::Arc;

use chrono::NaiveDate;

use crate::domain::dashboard::{DashboardProfile, StudentBoard};
use crate::domain::ports::{BoardRepo, RepoError};
use crate::domain::user::{CurrentUser, Profile};
use crate::error::AppError;

/// 首页聚合视图（领域视图，**非** SQLx 实体）。
#[derive(Debug, Clone)]
pub struct DashboardView {
    pub profile: DashboardProfile,
    pub board: StudentBoard,
}

/// 首页聚合服务。
pub struct DashboardService {
    board: Arc<dyn BoardRepo>,
}

impl DashboardService {
    pub fn new(board: Arc<dyn BoardRepo>) -> Self {
        Self { board }
    }

    /// 加载当前登录学生的首页聚合数据。
    pub async fn load(
        &self,
        user: &CurrentUser,
        profile: Option<&Profile>,
        _date: NaiveDate,
    ) -> Result<DashboardView, AppError> {
        if user.is_admin() {
            return Err(AppError::forbidden("仅学生可访问首页聚合"));
        }

        let display_name = profile
            .and_then(|value| value.display_name.clone())
            .or_else(|| Some(user.username.clone()));

        let board = self
            .board
            .student_board(user.user_id)
            .await
            .map_err(map_repo_error)?;

        Ok(DashboardView {
            profile: DashboardProfile {
                display_name,
            },
            board,
        })
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "dashboard read failed");
            AppError::internal("服务内部错误")
        }
    }
}

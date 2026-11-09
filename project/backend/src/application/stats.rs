//! 管理端大盘用例：仅管理员可读，缓存命中在 API 层完成。

use std::sync::Arc;

use crate::domain::ports::RepoError;
use crate::domain::stats::{AdminOverview, StatsRepo};
use crate::domain::user::{CurrentUser, Role};
use crate::error::AppError;

pub struct StatsService {
    repo: Arc<dyn StatsRepo>,
}

impl StatsService {
    pub fn new(repo: Arc<dyn StatsRepo>) -> Self {
        Self { repo }
    }

    pub async fn overview(&self, actor: &CurrentUser) -> Result<AdminOverview, AppError> {
        if !actor.roles.iter().any(|r| r.role == Role::Admin) {
            return Err(AppError::forbidden("仅管理员可查看平台大盘"));
        }
        self.repo.overview().await.map_err(map_repo_error)
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("统计服务不可用"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "stats repo error");
            AppError::internal("服务内部错误")
        }
        RepoError::NotFound => AppError::not_found("统计数据不存在"),
        RepoError::Conflict => AppError::coded(
            crate::error::ErrorCode::Conflict,
            "统计请求冲突",
        ),
    }
}

//! 制度文件用例编排：列表、详情、分类。
//!
//! 身份与学校范围一律取自 `CurrentUser`（由认证上下文注入），不信任请求参数。
//! 未关联学校 → 400（validation）；仓储错误统一映射为 5xx/409。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::regulation::{CategoryOption, RegulationDoc, RegulationFilter, RegulationRepo};
use crate::domain::user::CurrentUser;
use crate::error::{AppError, ErrorCode};

/// 制度文件服务。
pub struct RegulationService {
    repo: Arc<dyn RegulationRepo>,
}

impl RegulationService {
    pub fn new(repo: Arc<dyn RegulationRepo>) -> Self {
        Self { repo }
    }

    /// 分页列表（clauses 恒为空）。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: RegulationFilter,
    ) -> Result<(Vec<RegulationDoc>, i64), AppError> {
        let school_id = actor
            .school_id
            .ok_or_else(|| AppError::validation("当前用户未关联学校，无法查询制度文件"))?;
        self.repo
            .list(school_id, &filter)
            .await
            .map_err(map_repo_error)
    }

    /// 详情（含全部条款与拼接正文）。
    pub async fn get(
        &self,
        id: Uuid,
        actor: &CurrentUser,
    ) -> Result<RegulationDoc, AppError> {
        let school_id = actor
            .school_id
            .ok_or_else(|| AppError::validation("当前用户未关联学校，无法查询制度文件"))?;
        self.repo
            .get_by_id(id, school_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("制度文件不存在"))
    }

    /// 制度分类选项。
    pub async fn categories(&self) -> Result<Vec<CategoryOption>, AppError> {
        self.repo.categories().await.map_err(map_repo_error)
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("制度文件服务不可用"),
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "操作冲突"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "regulation repo error");
            AppError::internal("服务内部错误")
        }
    }
}
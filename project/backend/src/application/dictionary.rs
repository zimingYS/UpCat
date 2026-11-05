//! 字典用例编排：只读对任意已登录开放，写操作仅 system_admin。

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::dictionary::{
    CreateCategoryCmd, CreateItemCmd, DictCategory, DictItem, DictRepo, UpdateItemCmd,
};
use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::user::{CurrentUser, Role};
use crate::error::AppError;

pub struct DictionaryService {
    repo: Arc<dyn DictRepo>,
}

impl DictionaryService {
    pub fn new(repo: Arc<dyn DictRepo>) -> Self {
        Self { repo }
    }

    /// 拉取全部启用字典（任意已登录用户）
    pub async fn list_all(&self) -> Result<Vec<(DictCategory, Vec<DictItem>)>, AppError> {
        self.repo.list_all_enabled().await.map_err(map_repo_error)
    }

    /// 拉取单个分类的启用项（任意已登录用户）
    pub async fn list_category(&self, code: &str) -> Result<Vec<DictItem>, AppError> {
        self.repo
            .list_items_by_category(code)
            .await
            .map_err(map_repo_error)
    }

    pub async fn admin_list_categories(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<DictCategory>, AppError> {
        require_system_admin(actor)?;
        self.repo
            .admin_list_categories()
            .await
            .map_err(map_repo_error)
    }

    pub async fn admin_list_items(
        &self,
        actor: &CurrentUser,
        category_code: &str,
    ) -> Result<Vec<DictItem>, AppError> {
        require_system_admin(actor)?;
        self.repo
            .admin_list_items(category_code)
            .await
            .map_err(map_repo_error)
    }

    pub async fn create_category(
        &self,
        actor: &CurrentUser,
        cmd: CreateCategoryCmd,
    ) -> Result<DictCategory, AppError> {
        require_system_admin(actor)?;
        self.repo
            .create_category(cmd)
            .await
            .map_err(map_repo_error)
    }

    pub async fn create_item(
        &self,
        actor: &CurrentUser,
        cmd: CreateItemCmd,
    ) -> Result<DictItem, AppError> {
        require_system_admin(actor)?;
        self.repo.create_item(cmd).await.map_err(map_repo_error)
    }

    pub async fn update_item(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        cmd: UpdateItemCmd,
    ) -> Result<DictItem, AppError> {
        require_system_admin(actor)?;
        self.repo.update_item(id, cmd).await.map_err(map_repo_error)
    }

    pub async fn delete_item(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_system_admin(actor)?;
        self.repo.delete_item(id).await.map_err(map_repo_error)
    }
}

fn require_system_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.roles.iter().any(|r| r.role == Role::SystemAdmin) {
        Ok(())
    } else {
        Err(AppError::forbidden("仅系统管理员可维护字典"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("字典服务不可用"),
        RepoError::Conflict => AppError::coded(crate::error::ErrorCode::Conflict, "字典编码或值已存在"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "dictionary repo error");
            AppError::internal("服务内部错误")
        }
    }
}

#[allow(dead_code)]
fn _ensure_repo_result_used<T>(r: RepoResult<T>) -> Result<T, RepoError> {
    r
}
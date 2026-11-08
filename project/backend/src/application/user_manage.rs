//! 用户管理用例编排：仅 system_admin 可操作。

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::ports::PasswordHasher;
use crate::domain::ports::{RepoError, UserManageRepo};
use crate::domain::user::{CurrentUser, Role};
use crate::domain::user_manage::{CreateUserCmd, UpdateUserCmd, UserListFilter, UserRecord};
use crate::error::{AppError, ErrorCode, repo_error_to_app};

/// 用户管理仓储错误映射：保持既有用户可读文案，其余走统一映射。
fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("用户服务不可用"),
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "用户名已存在"),
        RepoError::NotFound => AppError::not_found("用户不存在"),
        other => repo_error_to_app(other, "user_manage"),
    }
}

pub struct UserManageService {
    repo: Arc<dyn UserManageRepo>,
    hasher: Arc<dyn PasswordHasher>,
}

impl UserManageService {
    pub fn new(repo: Arc<dyn UserManageRepo>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { repo, hasher }
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: UserListFilter,
    ) -> Result<Vec<UserRecord>, AppError> {
        require_system_admin(actor)?;
        self.repo.list(&filter).await.map_err(map_repo_error)
    }

    pub async fn count(
        &self,
        actor: &CurrentUser,
        filter: &UserListFilter,
    ) -> Result<i64, AppError> {
        require_system_admin(actor)?;
        self.repo.count(filter).await.map_err(map_repo_error)
    }

    pub async fn create(
        &self,
        actor: &CurrentUser,
        mut cmd: CreateUserCmd,
    ) -> Result<UserRecord, AppError> {
        require_system_admin(actor)?;
        cmd.password_hash = self
            .hasher
            .hash(&cmd.password_hash)
            .map_err(|_| AppError::internal("密码哈希失败"))?;
        self.repo.create(&cmd).await.map_err(map_repo_error)
    }

    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        mut cmd: UpdateUserCmd,
    ) -> Result<UserRecord, AppError> {
        require_system_admin(actor)?;
        if let Some(ref pw) = cmd.password_hash {
            cmd.password_hash = Some(
                self.hasher
                    .hash(pw)
                    .map_err(|_| AppError::internal("密码哈希失败"))?,
            );
        }
        self.repo.update(id, &cmd).await.map_err(map_repo_error)
    }

    pub async fn toggle_status(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<UserRecord, AppError> {
        require_system_admin(actor)?;
        if actor.user_id == id {
            return Err(AppError::forbidden("不能禁用/启用自己"));
        }
        self.repo.toggle_status(id).await.map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_system_admin(actor)?;
        if actor.user_id == id {
            return Err(AppError::forbidden("不能删除自己"));
        }
        self.repo.delete(id).await.map_err(map_repo_error)
    }
}

fn require_system_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.roles.iter().any(|r| r.role == Role::Admin) {
        Ok(())
    } else {
        Err(AppError::forbidden("仅管理员可管理用户"))
    }
}

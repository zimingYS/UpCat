//! 用户管理用例编排：仅 system_admin 可操作。

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::ports::PasswordHasher;
use crate::domain::user::{CurrentUser, Role};
use crate::domain::user_manage::{
    CreateUserCmd, StudentFilter, StudentRecord, StudentSummary, UpdateUserCmd, UserListFilter,
    UserManageRepo, UserRecord, map_repo_error,
};
use crate::error::AppError;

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

    /// 学生名单（只读，管理端学生页）。
    pub async fn list_students(
        &self,
        actor: &CurrentUser,
        filter: StudentFilter,
    ) -> Result<Vec<StudentRecord>, AppError> {
        require_system_admin(actor)?;
        self.repo
            .list_students(&filter)
            .await
            .map_err(map_repo_error)
    }

    pub async fn count_students(
        &self,
        actor: &CurrentUser,
        filter: &StudentFilter,
    ) -> Result<i64, AppError> {
        require_system_admin(actor)?;
        self.repo
            .count_students(filter)
            .await
            .map_err(map_repo_error)
    }

    /// 年级筛选项 + 顶部汇总卡片（口径固定全站学生，不受筛选影响）。
    pub async fn student_overview(
        &self,
        actor: &CurrentUser,
    ) -> Result<(Vec<String>, StudentSummary), AppError> {
        require_system_admin(actor)?;
        let grades = self.repo.student_grades().await.map_err(map_repo_error)?;
        let summary = self.repo.student_summary().await.map_err(map_repo_error)?;
        Ok((grades, summary))
    }
}

fn require_system_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.roles.iter().any(|r| r.role == Role::Admin) {
        Ok(())
    } else {
        Err(AppError::forbidden("仅管理员可管理用户"))
    }
}

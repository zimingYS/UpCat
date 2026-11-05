//! 用户管理领域模型与仓储端口。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};

/// 用户记录（管理端列表/详情用）。
#[derive(Debug, Clone)]
pub struct UserRecord {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub student_no: Option<String>,
    pub roles: Vec<String>,
    pub school_id: Option<Uuid>,
    pub school_name: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

/// 创建用户命令。
#[derive(Debug, Clone)]
pub struct CreateUserCmd {
    pub username: String,
    pub display_name: Option<String>,
    pub password_hash: String,
    pub roles: Vec<String>,
    pub student_no: Option<String>,
    pub school_id: Option<Uuid>,
}

/// 更新用户命令（所有字段可选，None 表示不修改）。
#[derive(Debug, Clone, Default)]
pub struct UpdateUserCmd {
    pub display_name: Option<String>,
    pub password_hash: Option<String>,
    pub roles: Option<Vec<String>>,
    pub student_no: Option<String>,
    pub school_id: Option<Uuid>,
}

/// 用户列表查询过滤。
#[derive(Debug, Clone, Default)]
pub struct UserListFilter {
    pub search: Option<String>,
    pub role: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

/// 用户管理仓储端口。
#[async_trait]
pub trait UserManageRepo: Send + Sync {
    async fn list(&self, filter: &UserListFilter) -> RepoResult<Vec<UserRecord>>;
    async fn count(&self, filter: &UserListFilter) -> RepoResult<i64>;
    async fn create(&self, cmd: &CreateUserCmd) -> RepoResult<UserRecord>;
    async fn update(&self, id: Uuid, cmd: &UpdateUserCmd) -> RepoResult<UserRecord>;
    async fn toggle_status(&self, id: Uuid) -> RepoResult<UserRecord>;
    async fn delete(&self, id: Uuid) -> RepoResult<()>;
}

/// 将 RepoError 映射为用户可读的消息（供 application 层复用）。
pub fn map_repo_error(err: RepoError) -> crate::error::AppError {
    match err {
        RepoError::Unavailable => crate::error::AppError::service_unavailable("用户服务不可用"),
        RepoError::Conflict => crate::error::AppError::coded(
            crate::error::ErrorCode::Conflict,
            "用户名已存在",
        ),
        RepoError::NotFound => crate::error::AppError::not_found("用户不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "user_manage repo error");
            crate::error::AppError::internal("服务内部错误")
        }
    }
}
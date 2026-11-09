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

/// 学生名单记录（管理端学生页用：账号字段 + 学生档案字段）。
///
/// 只读视图，不对应单张表：`users` 提供账号，`student_profiles` 提供学籍。
#[derive(Debug, Clone)]
pub struct StudentRecord {
    pub user_id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub student_no: Option<String>,
    pub grade: Option<String>,
    pub major: Option<String>,
    pub college: Option<String>,
    pub class_name: Option<String>,
    pub gpa: Option<f64>,
    pub school_name: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

/// 学生名单查询过滤。
#[derive(Debug, Clone, Default)]
pub struct StudentFilter {
    pub search: Option<String>,
    pub grade: Option<String>,
    pub status: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

/// 学生汇总（页面顶部卡片用）。
///
/// 口径固定为「全站学生账号」，**不随筛选条件变化**，避免卡片数字与列表条数互相误导。
#[derive(Debug, Clone, Default)]
pub struct StudentSummary {
    pub total: i64,
    pub active: i64,
    pub with_gpa: i64,
    pub avg_gpa: f64,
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

    // ---- 学生名单（只读视图，管理端学生页）----
    async fn list_students(&self, filter: &StudentFilter) -> RepoResult<Vec<StudentRecord>>;
    async fn count_students(&self, filter: &StudentFilter) -> RepoResult<i64>;
    /// 学生档案中已填写的年级去重列表（年级筛选项，倒序）。
    async fn student_grades(&self) -> RepoResult<Vec<String>>;
    async fn student_summary(&self) -> RepoResult<StudentSummary>;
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
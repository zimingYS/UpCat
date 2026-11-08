//! 用户管理领域模型与仓储端口。

use chrono::{DateTime, Utc};
use uuid::Uuid;

pub use crate::domain::ports::UserManageRepo;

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

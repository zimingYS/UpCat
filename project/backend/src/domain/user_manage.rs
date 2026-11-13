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
    pub email: Option<String>,
    pub phone: Option<String>,
    pub status: String,
    /// 头像相对路径，NULL = 未设置（前端回退首字母占位）。
    pub avatar_url: Option<String>,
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
    pub email: Option<String>,
    pub phone: Option<String>,
}

/// 更新用户命令（所有字段可选，None 表示不修改）。
#[derive(Debug, Clone, Default)]
pub struct UpdateUserCmd {
    pub display_name: Option<String>,
    pub password_hash: Option<String>,
    pub roles: Option<Vec<String>>,
    pub student_no: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

/// 用户列表查询过滤。
#[derive(Debug, Clone, Default)]
pub struct UserListFilter {
    pub search: Option<String>,
    pub role: Option<String>,
    /// 账号状态筛选：active / disabled；空表示不限。
    pub status: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

/// 学生名单记录（管理端学生页用：账号字段 + 学生档案字段）。
///
/// 只读视图，不对应单张表：`users` 提供账号，`student_profiles` 提供学籍，
/// `career_outcomes` 提供去向登记状态（未登记 = 无对应行）。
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
    pub status: String,
    /// 头像相对路径，NULL = 未设置。
    pub avatar_url: Option<String>,
    /// 指导老师账号 id；NULL = 未分配。
    pub advisor_id: Option<Uuid>,
    /// 指导老师显示名（教师端「我的学生」由本人过滤，此字段供管理端展示）。
    pub advisor_name: Option<String>,
    /// 去向登记状态：`pending` / `confirmed`；`None` = 未登记。
    pub dest_status: Option<String>,
    /// 去向摘要（列表行展示）：如「字节跳动」或「武汉大学」。
    pub dest_summary: Option<String>,
    /// 去向类别：`employment` / `further_study` / `job_hunting`。
    pub dest_kind: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 学生名单查询过滤。
#[derive(Debug, Clone, Default)]
pub struct StudentFilter {
    pub search: Option<String>,
    pub grade: Option<String>,
    pub status: Option<String>,
    /// 班级精确筛选（`student_profiles.class_name`）。
    pub class_name: Option<String>,
    /// 去向登记状态筛选：`pending` / `confirmed` / `none`（未登记）。
    pub dest_status: Option<String>,
    /// 仅看某位指导老师名下的学生（教师端传入本人 id；管理端为 None 表示全站）。
    pub advisor_id: Option<Uuid>,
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
    /// 去向待确认人数（career_outcomes.status = pending）。
    pub dest_pending: i64,
    /// 去向已确认人数（career_outcomes.status = confirmed）。
    pub dest_confirmed: i64,
    /// 未登记去向的人数（无 career_outcomes 行）。
    pub dest_unregistered: i64,
    /// 当前口径下涉及的不同班级数（教师端「我带 N 个班」）。
    pub classes: i64,
}

/// 升学目标条目（管理端学生详情用）。
#[derive(Debug, Clone)]
pub struct StudyTargetRecord {
    /// `kaoyan` / `baoyan` / `liuxue` / `job`
    pub kind: String,
    /// `considering` / `preparing` / `submitted` / `abandoned`
    pub status: String,
    pub note: Option<String>,
    /// 目标院校名（institutions.name；未关联为 None）。
    pub institution_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 去向登记条目（管理端学生详情用，一学生最多一条）。
#[derive(Debug, Clone)]
pub struct DestinationInfoRecord {
    /// `further_study` / `employment` / `job_hunting`
    pub kind: String,
    /// `pending` / `confirmed` / `rejected`
    pub status: String,
    pub company: Option<String>,
    pub institution_name: Option<String>,
    pub position: Option<String>,
    pub reject_reason: Option<String>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

/// 管理端学生详情聚合（学籍 + 测评 + 升学目标 + 去向）。
#[derive(Debug, Clone)]
pub struct StudentDetailRecord {
    pub user_id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// 头像相对路径，NULL = 未设置。
    pub avatar_url: Option<String>,
    /// 指导老师账号 id / 显示名；未分配均为 None。
    pub advisor_id: Option<Uuid>,
    pub advisor_name: Option<String>,
    pub student_no: Option<String>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub major: Option<String>,
    pub college: Option<String>,
    pub gpa: Option<f64>,
    pub goal_direction: Option<String>,
    pub skill_tags: Vec<String>,
    pub bio: Option<String>,
    /// 最近一次霍兰德测评代码（如 `IRC`）；未测评 None。
    pub holland_code: Option<String>,
    pub targets: Vec<StudyTargetRecord>,
    pub destination: Option<DestinationInfoRecord>,
}

/// 指导老师选项（管理端分配下拉用）。
#[derive(Debug, Clone)]
pub struct TeacherRecord {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    /// 当前名下学生数，便于分配时均衡。
    pub student_count: i64,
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
    async fn student_grades(&self, advisor_id: Option<Uuid>) -> RepoResult<Vec<String>>;
    /// 学生档案中已填写的班级去重列表（班级筛选项）。
    async fn student_classes(&self, advisor_id: Option<Uuid>) -> RepoResult<Vec<String>>;
    async fn student_summary(&self, advisor_id: Option<Uuid>) -> RepoResult<StudentSummary>;
    /// 单个学生的详情聚合（学籍 + 测评 + 升学目标 + 去向）。
    async fn student_detail(&self, user_id: Uuid) -> RepoResult<Option<StudentDetailRecord>>;

    // ---- 师生绑定 ----
    /// 教师账号列表（含名下学生数），供管理端分配。
    async fn list_teachers(&self) -> RepoResult<Vec<TeacherRecord>>;
    /// 设置/清除学生的指导老师；学生或老师不存在时返回 NotFound。
    async fn set_advisor(&self, student_id: Uuid, advisor_id: Option<Uuid>) -> RepoResult<()>;
    /// 按年级 + 班级批量设置指导老师（班主任制：一个班一个老师），返回受影响学生数。
    /// `advisor_id = None` 表示解除该班全部学生的指导老师。
    async fn assign_advisor_by_class(
        &self,
        grade: &str,
        class_name: &str,
        advisor_id: Option<Uuid>,
    ) -> RepoResult<u64>;
}

/// 将 RepoError 映射为用户可读的消息（供 application 层复用）。
pub fn map_repo_error(err: RepoError) -> crate::error::AppError {
    match err {
        RepoError::Unavailable => crate::error::AppError::service_unavailable("用户服务不可用"),
        RepoError::Conflict => {
            crate::error::AppError::coded(crate::error::ErrorCode::Conflict, "用户名已存在")
        }
        RepoError::NotFound => crate::error::AppError::not_found("用户不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "user_manage repo error");
            crate::error::AppError::internal("服务内部错误")
        }
    }
}

//! 报修领域模型、受控状态与状态机纯规则。
//!
//! "为什么"：
//! - 状态流转是报修业务的核心不变量，集中为**纯函数**（不触库、不依赖 axum/sqlx），便于单测与复用；
//! - 仅允许"顺序推进"的主链 `submitted→accepted→processing→pending_confirmation→completed`，
//!   禁止跳级与倒退（避免"未受理即完工"之类不可审计的状态），保证事件历史线性；
//! - 角色校验下沉到领域层：受理/开始/请求确认必须由**报修管理员**执行，确认完成必须由**工单本人**执行，
//!   从而杜绝"管理员代学生确认完成"这类越权（对齐 api.md §5.3 的领域服务校验要求）。
//! - 本轮只驱动 5 个状态；`rejected`/`cancelled` 为 P1，本轮仅作为受控取值保留。

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::user::{CurrentUser, Role};

/// 受控状态（对齐 api.md §5.3 的七值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairStatus {
    Submitted,
    Accepted,
    Processing,
    PendingConfirmation,
    Completed,
    Rejected,
    Cancelled,
}

impl RepairStatus {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "submitted" => Some(Self::Submitted),
            "accepted" => Some(Self::Accepted),
            "processing" => Some(Self::Processing),
            "pending_confirmation" => Some(Self::PendingConfirmation),
            "completed" => Some(Self::Completed),
            "rejected" => Some(Self::Rejected),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::Accepted => "accepted",
            Self::Processing => "processing",
            Self::PendingConfirmation => "pending_confirmation",
            Self::Completed => "completed",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
        }
    }

    /// 终态：不再允许任何迁移（本轮仅 `completed`）。
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed)
    }
}

/// 本轮驱动的状态迁移动作（P1 的 reject/cancel/assign/reopen 不在本轮）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionAction {
    Accept,
    Start,
    RequestConfirmation,
    ConfirmCompletion,
}

impl TransitionAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Start => "start",
            Self::RequestConfirmation => "request_confirmation",
            Self::ConfirmCompletion => "confirm_completion",
        }
    }

    /// 该动作针对的请求路径后缀（用于错误提示与审计备注）。
    pub fn remark(self) -> &'static str {
        match self {
            Self::Accept => "管理员受理",
            Self::Start => "开始处理",
            Self::RequestConfirmation => "请求学生确认",
            Self::ConfirmCompletion => "学生确认完成",
        }
    }
}

/// 操作者类别（由 `application` 依据 `AuthContext` 与工单归属归约）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    /// 工单创建者本人（学生）。
    Owner,
    /// 具备报修管理权限的管理员。
    RepairAdmin,
}

/// 状态机具名错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairTransitionError {
    /// 当前状态与动作不构成允许的迁移（跳级/倒退/未受理即完工等）。
    NotAllowed {
        from: RepairStatus,
        action: TransitionAction,
    },
    /// 迁移本身合法，但操作者角色不符。
    WrongActor { action: TransitionAction },
    /// 已是终态，不允许再变更。
    TerminalState { from: RepairStatus },
}

impl RepairTransitionError {
    pub fn message(&self) -> String {
        match self {
            Self::NotAllowed { from, action } => format!(
                "当前状态 {} 不允许执行 {}",
                from.as_str(),
                action.as_str()
            ),
            Self::WrongActor { action } => {
                format!("当前用户无权执行 {}", action.as_str())
            }
            Self::TerminalState { from } => format!("工单已处于终态 {}，不可再变更", from.as_str()),
        }
    }
}

/// 状态机：返回目标状态，或具名错误（**不 panic**）。
///
/// 判定顺序（"为什么"）：先排除终态，再判断"(当前状态, 动作)"是否在允许矩阵内，
/// 最后校验操作者角色——这样"非法迁移"与"角色不符"能返回不同错误码（409 vs 403）。
pub fn next_status(
    current: RepairStatus,
    action: TransitionAction,
    actor: ActorKind,
) -> Result<RepairStatus, RepairTransitionError> {
    use TransitionAction::{Accept, ConfirmCompletion, RequestConfirmation, Start};

    if current.is_terminal() {
        return Err(RepairTransitionError::TerminalState { from: current });
    }

    let (expected_actor, next) = match (current, action) {
        (RepairStatus::Submitted, Accept) => (ActorKind::RepairAdmin, RepairStatus::Accepted),
        (RepairStatus::Accepted, Start) => (ActorKind::RepairAdmin, RepairStatus::Processing),
        (RepairStatus::Processing, RequestConfirmation) => {
            (ActorKind::RepairAdmin, RepairStatus::PendingConfirmation)
        }
        (RepairStatus::PendingConfirmation, ConfirmCompletion) => {
            (ActorKind::Owner, RepairStatus::Completed)
        }
        _ => {
            return Err(RepairTransitionError::NotAllowed {
                from: current,
                action,
            });
        }
    };

    if actor != expected_actor {
        return Err(RepairTransitionError::WrongActor { action });
    }
    Ok(next)
}

/// 字段规则错误（对齐 DB CHECK，做到领域与数据库双层一致）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairFieldError {
    pub field: &'static str,
    pub reason: String,
}

impl RepairFieldError {
    pub fn message(&self) -> String {
        format!("字段 {} 不合法：{}", self.field, self.reason)
    }
}

pub const BUILDING_MAX_CHARS: usize = 200;
pub const ROOM_MAX_CHARS: usize = 200;
pub const LOCATION_DETAIL_MAX_CHARS: usize = 200;
pub const DESCRIPTION_MAX_CHARS: usize = 2000;
pub const CLIENT_REQUEST_ID_MAX_CHARS: usize = 64;

fn field_error(field: &'static str, reason: impl Into<String>) -> RepairFieldError {
    RepairFieldError {
        field,
        reason: reason.into(),
    }
}

/// 创建命令字段校验（按**字符数**计，与 DB `char_length` 一致）。
pub fn validate_create(cmd: &NewRepairTicket) -> Result<(), RepairFieldError> {
    let building_len = cmd.building.chars().count();
    if cmd.building.trim().is_empty() {
        return Err(field_error("building", "不能为空"));
    }
    if building_len > BUILDING_MAX_CHARS {
        return Err(field_error(
            "building",
            format!("长度不得超过 {BUILDING_MAX_CHARS} 字符"),
        ));
    }

    if cmd.room.trim().is_empty() {
        return Err(field_error("room", "不能为空"));
    }
    if cmd.room.chars().count() > ROOM_MAX_CHARS {
        return Err(field_error(
            "room",
            format!("长度不得超过 {ROOM_MAX_CHARS} 字符"),
        ));
    }

    if let Some(detail) = &cmd.location_detail {
        if detail.chars().count() > LOCATION_DETAIL_MAX_CHARS {
            return Err(field_error(
                "location_detail",
                format!("长度不得超过 {LOCATION_DETAIL_MAX_CHARS} 字符"),
            ));
        }
    }

    if cmd.description.trim().is_empty() {
        return Err(field_error("description", "不能为空"));
    }
    if cmd.description.chars().count() > DESCRIPTION_MAX_CHARS {
        return Err(field_error(
            "description",
            format!("长度不得超过 {DESCRIPTION_MAX_CHARS} 字符"),
        ));
    }

    if let Some(key) = &cmd.client_request_id {
        if key.trim().is_empty() {
            return Err(field_error("client_request_id", "不能为空字符串"));
        }
        if key.chars().count() > CLIENT_REQUEST_ID_MAX_CHARS {
            return Err(field_error(
                "client_request_id",
                format!("长度不得超过 {CLIENT_REQUEST_ID_MAX_CHARS} 字符"),
            ));
        }
    }

    Ok(())
}

/// 报修分类。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairCategory {
    pub id: Uuid,
    pub school_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub name: String,
    pub code: Option<String>,
    pub enabled: bool,
    pub sort_order: i32,
}

/// 创建工单命令（`creator_id`/`school_id`/`campus_id` 由 `application` 取自认证上下文，禁止来自请求体）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRepairTicket {
    pub creator_id: Uuid,
    pub school_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub category_id: Uuid,
    pub building: String,
    pub room: String,
    pub location_detail: Option<String>,
    pub description: String,
    pub client_request_id: Option<String>,
}

/// 报修工单。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairTicket {
    pub id: Uuid,
    pub ticket_no: String,
    pub school_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub creator_id: Uuid,
    pub category_id: Uuid,
    pub building: String,
    pub room: String,
    pub location_detail: Option<String>,
    pub description: String,
    pub status: RepairStatus,
    pub assignee_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 工单事件（只追加）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairTicketEvent {
    pub id: Uuid,
    pub ticket_id: Uuid,
    pub operator_id: Uuid,
    pub old_status: Option<RepairStatus>,
    pub new_status: RepairStatus,
    pub remark: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 创建成功结果（返回编号供响应使用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedTicket {
    pub id: Uuid,
    pub ticket_no: String,
}

/// 列表过滤条件。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TicketFilter {
    pub status: Option<RepairStatus>,
    pub category_id: Option<Uuid>,
    pub created_from: Option<NaiveDate>,
    pub created_to: Option<NaiveDate>,
}

/// 管理员可见范围：`None` 表示全局（不按学校过滤）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketScope {
    pub school_ids: Option<Vec<Uuid>>,
    pub campus_id: Option<Uuid>,
}

/// 分页参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub page: u32,
    pub page_size: u32,
}

impl Page {
    pub const MAX_PAGE_SIZE: u32 = 100;
    pub fn offset(self) -> i64 {
        i64::from(self.page.saturating_sub(1)) * i64::from(self.page_size)
    }
}

/// 分页结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageResult<T> {
    pub items: Vec<T>,
    pub total: i64,
}

/// 状态迁移请求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionRequest {
    pub ticket_id: Uuid,
    pub expected_from: RepairStatus,
    pub to_status: RepairStatus,
    pub operator_id: Uuid,
    pub remark: Option<String>,
}

/// 状态迁移结果（供上层区分 409 / 404）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionOutcome {
    Applied,
    /// 条件更新影响 0 行但工单存在：并发下状态已被他人改变。
    Conflict,
    NotFound,
}

/// 是否具备报修管理身份（仅 `service_admin`/`system_admin`，**不含** `knowledge_admin`，见 R19）。
pub fn is_repair_admin(actor: &CurrentUser) -> bool {
    actor
        .roles
        .iter()
        .any(|assignment| matches!(assignment.role, Role::ServiceAdmin | Role::SystemAdmin))
}

/// 是否可在指定学校/校区范围操作报修。
pub fn can_operate_repair(
    actor: &CurrentUser,
    school_id: Option<Uuid>,
    campus_id: Option<Uuid>,
) -> bool {
    actor.roles.iter().any(|assignment| match assignment.role {
        Role::SystemAdmin => true,
        Role::ServiceAdmin => assignment.scope.covers(school_id, campus_id),
        Role::KnowledgeAdmin | Role::Student => false,
    })
}

/// 管理员可管理的学校集合：`None` = 全局（不过滤）。
///
/// "为什么"：`CurrentUser.school_id` 来自学生资料（管理员可能为空），因此范围必须从
/// **角色授权的 `scope_id`** 推导，否则会漏过滤而泄露他校工单。
pub fn managed_school_ids(actor: &CurrentUser) -> Option<Vec<Uuid>> {
    if actor.roles.iter().any(|assignment| {
        matches!(assignment.role, Role::SystemAdmin) && assignment.scope.scope_type == "global"
    }) {
        return None;
    }
    let mut schools: Vec<Uuid> = actor
        .roles
        .iter()
        .filter(|assignment| matches!(assignment.role, Role::ServiceAdmin))
        .filter(|assignment| assignment.scope.scope_type == "school")
        .filter_map(|assignment| assignment.scope.scope_id)
        .collect();
    schools.sort();
    schools.dedup();
    Some(schools)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::user::{RoleAssignment, Scope};

    fn assignment(role: Role, scope_type: &str, scope_id: Option<Uuid>) -> RoleAssignment {
        RoleAssignment {
            role,
            scope: Scope {
                scope_type: scope_type.to_string(),
                scope_id,
            },
        }
    }

    fn cmd() -> NewRepairTicket {
        NewRepairTicket {
            creator_id: Uuid::new_v4(),
            school_id: Uuid::new_v4(),
            campus_id: None,
            category_id: Uuid::new_v4(),
            building: "5号宿舍楼".to_string(),
            room: "302".to_string(),
            location_detail: Some("卫生间".to_string()),
            description: "水龙头持续漏水".to_string(),
            client_request_id: None,
        }
    }

    #[test]
    fn status_is_controlled_seven_values() {
        for value in [
            "submitted",
            "accepted",
            "processing",
            "pending_confirmation",
            "completed",
            "rejected",
            "cancelled",
        ] {
            assert!(RepairStatus::from_str(value).is_some(), "{value}");
        }
        assert!(RepairStatus::from_str("closed").is_none());
        assert_eq!(RepairStatus::Completed.as_str(), "completed");
        assert!(RepairStatus::Completed.is_terminal());
        assert!(!RepairStatus::Submitted.is_terminal());
    }

    #[test]
    fn allowed_transitions_pass() {
        use TransitionAction::*;
        assert_eq!(
            next_status(
                RepairStatus::Submitted,
                Accept,
                ActorKind::RepairAdmin
            ),
            Ok(RepairStatus::Accepted)
        );
        assert_eq!(
            next_status(RepairStatus::Accepted, Start, ActorKind::RepairAdmin),
            Ok(RepairStatus::Processing)
        );
        assert_eq!(
            next_status(
                RepairStatus::Processing,
                RequestConfirmation,
                ActorKind::RepairAdmin
            ),
            Ok(RepairStatus::PendingConfirmation)
        );
        assert_eq!(
            next_status(
                RepairStatus::PendingConfirmation,
                ConfirmCompletion,
                ActorKind::Owner
            ),
            Ok(RepairStatus::Completed)
        );
    }

    #[test]
    fn skipped_and_reverse_transitions_are_rejected() {
        use TransitionAction::*;
        assert!(matches!(
            next_status(
                RepairStatus::Submitted,
                Start,
                ActorKind::RepairAdmin
            ),
            Err(RepairTransitionError::NotAllowed { .. })
        ));
        assert!(matches!(
            next_status(
                RepairStatus::Processing,
                Accept,
                ActorKind::RepairAdmin
            ),
            Err(RepairTransitionError::NotAllowed { .. })
        ));
        assert!(matches!(
            next_status(
                RepairStatus::Completed,
                Accept,
                ActorKind::RepairAdmin
            ),
            Err(RepairTransitionError::TerminalState { .. })
        ));
    }

    #[test]
    fn wrong_actor_is_rejected() {
        use TransitionAction::*;
        // 学生尝试受理
        assert_eq!(
            next_status(RepairStatus::Submitted, Accept, ActorKind::Owner),
            Err(RepairTransitionError::WrongActor { action: Accept })
        );
        // 管理员代学生确认完成
        assert_eq!(
            next_status(
                RepairStatus::PendingConfirmation,
                ConfirmCompletion,
                ActorKind::RepairAdmin
            ),
            Err(RepairTransitionError::WrongActor {
                action: ConfirmCompletion
            })
        );
    }

    #[test]
    fn create_validation_covers_required_and_length() {
        let mut value = cmd();
        value.description = "  ".to_string();
        assert_eq!(
            validate_create(&value).unwrap_err().field,
            "description"
        );

        let mut value = cmd();
        value.building = String::new();
        assert_eq!(validate_create(&value).unwrap_err().field, "building");

        let mut value = cmd();
        value.room = "x".repeat(ROOM_MAX_CHARS + 1);
        assert_eq!(validate_create(&value).unwrap_err().field, "room");

        let mut value = cmd();
        value.description = "x".repeat(DESCRIPTION_MAX_CHARS + 1);
        assert_eq!(
            validate_create(&value).unwrap_err().field,
            "description"
        );

        let mut value = cmd();
        value.client_request_id = Some(String::new());
        assert_eq!(
            validate_create(&value).unwrap_err().field,
            "client_request_id"
        );

        assert!(validate_create(&cmd()).is_ok());
    }

    #[test]
    fn repair_admin_excludes_knowledge_admin() {
        let school = Uuid::new_v4();
        let actor = CurrentUser {
            user_id: Uuid::new_v4(),
            username: "t".to_string(),
            roles: vec![assignment(Role::KnowledgeAdmin, "school", Some(school))],
            school_id: Some(school),
            campus_id: None,
        };
        assert!(!is_repair_admin(&actor));
        assert!(managed_school_ids(&actor).unwrap().is_empty());
    }

    #[test]
    fn managed_school_ids_distinguishes_global_and_scoped() {
        let school = Uuid::new_v4();
        let scoped = CurrentUser {
            user_id: Uuid::new_v4(),
            username: "t".to_string(),
            roles: vec![assignment(Role::ServiceAdmin, "school", Some(school))],
            school_id: None,
            campus_id: None,
        };
        assert_eq!(managed_school_ids(&scoped), Some(vec![school]));

        let global = CurrentUser {
            user_id: Uuid::new_v4(),
            username: "t".to_string(),
            roles: vec![assignment(Role::SystemAdmin, "global", None)],
            school_id: None,
            campus_id: None,
        };
        assert_eq!(managed_school_ids(&global), None);
    }
}
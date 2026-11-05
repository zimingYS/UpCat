//! 报修用例编排：分类查询、创建、本人/范围列表、详情、事件、状态迁移。
//!
//! 分层职责："业务规则（状态机/字段校验）"委托 `domain::repair` 的纯函数；
//! 本层只做取数、**数据隔离与授权**、事务结果映射；不实现 HTTP 细节，也不返回 SQLx 实体。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::ports::{RepairCategoryRepo, RepairEventRepo, RepairTicketRepo, RepoError};
use crate::domain::repair::{
    ASSIGN_REASON_MAX_CHARS, ActorKind, AssignRequest, CANCEL_REASON_MAX_CHARS, CreatedTicket,
    NewRepairTicket, Page, PageResult, REJECT_REASON_MAX_CHARS, REOPEN_REASON_MAX_CHARS,
    RepairCategory, RepairFieldError, RepairStatus, RepairTicket, RepairTicketEvent,
    RepairTransitionError, TicketFilter, TicketScope, TransitionAction, TransitionOutcome,
    TransitionRequest, can_operate_repair, is_repair_admin, managed_school_ids, next_status,
    validate_create, validate_optional_reason, validate_required_reason,
};
use crate::domain::user::CurrentUser;
use crate::error::{AppError, ErrorCode};

/// 创建报修的输入（`attachment_ids` 本轮不落库，见 R6；身份与学校范围**不在此处**）。
#[derive(Debug, Clone)]
pub struct CreateRepairInput {
    pub category_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub building: String,
    pub room: String,
    pub location_detail: Option<String>,
    pub description: String,
    pub client_request_id: Option<String>,
}

/// 报修服务（用例编排）。
pub struct RepairService {
    categories: Arc<dyn RepairCategoryRepo>,
    tickets: Arc<dyn RepairTicketRepo>,
    events: Arc<dyn RepairEventRepo>,
}

impl RepairService {
    pub fn new(
        categories: Arc<dyn RepairCategoryRepo>,
        tickets: Arc<dyn RepairTicketRepo>,
        events: Arc<dyn RepairEventRepo>,
    ) -> Self {
        Self {
            categories,
            tickets,
            events,
        }
    }

    /// 查询当前用户可见的可用报修分类。
    pub async fn list_categories(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<RepairCategory>, AppError> {
        if is_repair_admin(actor) {
            let school_ids = managed_school_ids(actor);
            return self
                .categories
                .list_by_schools(school_ids.as_deref())
                .await
                .map_err(map_repo_error);
        }
        let school_id = actor
            .school_id
            .ok_or_else(|| AppError::validation("当前用户未关联学校，无法查询报修分类"))?;
        self.categories
            .list_available(school_id, actor.campus_id)
            .await
            .map_err(map_repo_error)
    }

    /// 创建工单：字段校验 → 分类可用性校验（范围内且启用）→ 事务内建单 + 创建事件。
    ///
    /// `creator_id`/`school_id` 一律取自认证上下文，**绝不**信任请求体（api.md §5.2）。
    pub async fn create(
        &self,
        input: CreateRepairInput,
        actor: &CurrentUser,
    ) -> Result<CreatedTicket, AppError> {
        let school_id = actor
            .school_id
            .ok_or_else(|| AppError::validation("当前用户未关联学校，无法提交报修"))?;

        let cmd = NewRepairTicket {
            creator_id: actor.user_id,
            school_id,
            campus_id: input.campus_id,
            category_id: input.category_id,
            building: input.building,
            room: input.room,
            location_detail: input.location_detail,
            description: input.description,
            client_request_id: input.client_request_id,
        };
        validate_create(&cmd).map_err(map_field_error)?;

        // 分类必须"属于本校且启用"，避免跨校/停用分类被写入（R7/R12）。
        self.categories
            .find_available(cmd.category_id, cmd.school_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("报修分类不存在或不可用"))?;

        self.tickets.create(&cmd).await.map_err(map_repo_error)
    }

    /// 本人报修列表（恒以 `creator_id = actor.user_id` 过滤）。
    pub async fn list_mine(
        &self,
        actor: &CurrentUser,
        status: Option<RepairStatus>,
        page: Page,
    ) -> Result<PageResult<RepairTicket>, AppError> {
        self.tickets
            .list_by_creator(actor.user_id, status, page)
            .await
            .map_err(map_repo_error)
    }

    /// 管理端范围列表：非管理员 → 403；显式请求越范围学校 → 403（R15 默认口径）。
    pub async fn list_scope(
        &self,
        actor: &CurrentUser,
        filter: &TicketFilter,
        requested_school: Option<Uuid>,
        requested_campus: Option<Uuid>,
        page: Page,
    ) -> Result<PageResult<RepairTicket>, AppError> {
        if !is_repair_admin(actor) {
            return Err(AppError::forbidden("需要报修管理员权限"));
        }

        // 管理员可见学校集合来自**角色授权 scope**（而非学生资料），避免漏过滤泄露他校工单。
        let managed = managed_school_ids(actor);
        let school_ids = match requested_school {
            Some(school) => {
                let allowed = match &managed {
                    None => true,
                    Some(list) => list.contains(&school),
                };
                if !allowed {
                    return Err(AppError::forbidden("无权查看该学校范围的工单"));
                }
                Some(vec![school])
            }
            None => managed,
        };

        let scope = TicketScope {
            school_ids,
            campus_id: requested_campus,
        };
        self.tickets
            .list_by_scope(&scope, filter, page)
            .await
            .map_err(map_repo_error)
    }

    /// 工单详情（本人或授权管理员可见）。
    pub async fn get(
        &self,
        ticket_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<RepairTicket, AppError> {
        self.require_visible(ticket_id, actor).await
    }

    /// 工单流转历史（可见性同详情）。
    pub async fn list_events(
        &self,
        ticket_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<Vec<RepairTicketEvent>, AppError> {
        let _ = self.require_visible(ticket_id, actor).await?;
        self.events
            .list_by_ticket(ticket_id)
            .await
            .map_err(map_repo_error)
    }

    /// 状态迁移（B5-S1 入口）：签名与行为**逐字不变**，备注使用动作默认文案。
    pub async fn transition(
        &self,
        ticket_id: Uuid,
        action: TransitionAction,
        actor: &CurrentUser,
    ) -> Result<RepairTicket, AppError> {
        self.apply_transition_with_remark(ticket_id, action, None, actor)
            .await
    }

    /// 带处置原因的迁移（B5-S2 P1）：`cancel` 原因可选、`reject`/`reopen` 必填。
    ///
    /// 原因校验先于工单读取与状态机判定：参数非法直接 400，避免无谓的数据库访问与状态泄露。
    pub async fn transition_with_reason(
        &self,
        ticket_id: Uuid,
        action: TransitionAction,
        reason: Option<String>,
        actor: &CurrentUser,
    ) -> Result<RepairTicket, AppError> {
        match action {
            TransitionAction::Cancel => {
                validate_optional_reason(reason.as_deref(), CANCEL_REASON_MAX_CHARS)
                    .map_err(map_field_error)?;
            }
            TransitionAction::Reject => {
                validate_required_reason(reason.as_deref(), REJECT_REASON_MAX_CHARS)
                    .map_err(map_field_error)?;
            }
            TransitionAction::Reopen => {
                validate_required_reason(reason.as_deref(), REOPEN_REASON_MAX_CHARS)
                    .map_err(map_field_error)?;
            }
            // 仅 P1 三类动作支持自定义原因。
            _ => return Err(AppError::validation("该动作不支持自定义原因")),
        }

        // 空白原因视同未填写，回退动作默认文案（避免写入空备注）。
        let normalized = reason.filter(|value| !value.trim().is_empty());
        self.apply_transition_with_remark(ticket_id, action, normalized, actor)
            .await
    }

    /// 分派处理人（B5-S2 P1）：仅报修管理员；**不改变状态**；被分派人须覆盖工单学校范围。
    pub async fn assign(
        &self,
        ticket_id: Uuid,
        assignee_id: Option<Uuid>,
        reason: Option<String>,
        actor: &CurrentUser,
    ) -> Result<RepairTicket, AppError> {
        validate_optional_reason(reason.as_deref(), ASSIGN_REASON_MAX_CHARS)
            .map_err(map_field_error)?;

        let ticket = self
            .tickets
            .find_by_id(ticket_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("工单不存在"))?;

        // 角色/范围口径（P1-R7 建议默认）：非报修管理员 → 403；范围外/不可见 → 404。
        if !is_repair_admin(actor) {
            return Err(AppError::forbidden("需要报修管理员权限"));
        }
        if !can_operate_repair(actor, Some(ticket.school_id), ticket.campus_id) {
            return Err(AppError::not_found("工单不存在"));
        }

        // 状态机：终态 → 409；仅"在役"状态可分派（矩阵见 domain::repair::next_status）。
        let _ = next_status(
            ticket.status,
            TransitionAction::Assign,
            ActorKind::RepairAdmin,
        )
        .map_err(map_transition_error)?;

        // 被分派人必须覆盖工单学校范围（P1-R5/R12 建议默认）；`None` 表示清空分派。
        if let Some(assignee_id) = assignee_id {
            let allowed = self
                .tickets
                .assignee_manages_school(assignee_id, ticket.school_id)
                .await
                .map_err(map_repo_error)?;
            if !allowed {
                return Err(AppError::Validation {
                    message: "被分派人不是该学校范围内的报修管理员".to_string(),
                    details: Some(serde_json::json!({ "field": "assignee_id" })),
                });
            }
        }

        let request = AssignRequest {
            ticket_id,
            expected_status: ticket.status,
            assignee_id,
            operator_id: actor.user_id,
            remark: reason
                .filter(|value| !value.trim().is_empty())
                .or_else(|| Some(TransitionAction::Assign.remark().to_string())),
        };

        match self
            .tickets
            .assign(&request)
            .await
            .map_err(map_repo_error)?
        {
            // 重新读取以返回权威状态与时间戳。
            TransitionOutcome::Applied => self
                .tickets
                .find_by_id(ticket_id)
                .await
                .map_err(map_repo_error)?
                .ok_or_else(|| AppError::not_found("工单不存在")),
            TransitionOutcome::Conflict => Err(AppError::coded(
                ErrorCode::InvalidStateTransition,
                "工单状态已变更，请刷新后重试",
            )),
            TransitionOutcome::NotFound => Err(AppError::not_found("工单不存在")),
        }
    }

    /// 迁移内核：先判可见性/角色（403/404）→ 再判状态机（409）→ 事务内"改状态 + 写事件"。
    ///
    /// `remark = None` 时回退 `action.remark()` 默认文案（保证 B5-S1 四个 Handler 行为不变）。
    async fn apply_transition_with_remark(
        &self,
        ticket_id: Uuid,
        action: TransitionAction,
        remark: Option<String>,
        actor: &CurrentUser,
    ) -> Result<RepairTicket, AppError> {
        let ticket = self
            .tickets
            .find_by_id(ticket_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("工单不存在"))?;

        let kind = if actor.can_access_self(ticket.creator_id) {
            ActorKind::Owner
        } else if can_operate_repair(actor, Some(ticket.school_id), ticket.campus_id) {
            ActorKind::RepairAdmin
        } else {
            // 不可见：对学生/越范围管理员均不泄露工单存在性。
            return Err(AppError::not_found("工单不存在"));
        };

        let target = next_status(ticket.status, action, kind).map_err(map_transition_error)?;
        let request = TransitionRequest {
            ticket_id,
            expected_from: ticket.status,
            to_status: target,
            operator_id: actor.user_id,
            remark: remark.or_else(|| Some(action.remark().to_string())),
        };

        match self
            .tickets
            .apply_transition(&request)
            .await
            .map_err(map_repo_error)?
        {
            // 重新读取以返回权威状态与时间戳。
            TransitionOutcome::Applied => self
                .tickets
                .find_by_id(ticket_id)
                .await
                .map_err(map_repo_error)?
                .ok_or_else(|| AppError::not_found("工单不存在")),
            TransitionOutcome::Conflict => Err(AppError::coded(
                ErrorCode::InvalidStateTransition,
                "工单状态已变更，请刷新后重试",
            )),
            TransitionOutcome::NotFound => Err(AppError::not_found("工单不存在")),
        }
    }

    /// 可见性判定：本人或授权管理员；否则按"不可见"处理（404）。
    async fn require_visible(
        &self,
        ticket_id: Uuid,
        actor: &CurrentUser,
    ) -> Result<RepairTicket, AppError> {
        let ticket = self
            .tickets
            .find_by_id(ticket_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("工单不存在"))?;
        if actor.can_access_self(ticket.creator_id)
            || can_operate_repair(actor, Some(ticket.school_id), ticket.campus_id)
        {
            Ok(ticket)
        } else {
            Err(AppError::not_found("工单不存在"))
        }
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 幂等键命中：同一请求已创建过工单（409，不产生重复工单，见 R14）。
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "重复提交：该请求已创建过工单"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

fn map_field_error(err: RepairFieldError) -> AppError {
    AppError::Validation {
        message: err.message(),
        details: Some(serde_json::json!({ "field": err.field })),
    }
}

fn map_transition_error(err: RepairTransitionError) -> AppError {
    let message = err.message();
    match err {
        // 角色不符属"已认证但无权" → 403。
        RepairTransitionError::WrongActor { .. } => AppError::forbidden(message),
        // 非法迁移 / 终态再变更 → 409 INVALID_STATE_TRANSITION。
        RepairTransitionError::NotAllowed { .. } | RepairTransitionError::TerminalState { .. } => {
            AppError::coded(ErrorCode::InvalidStateTransition, message)
        }
    }
}

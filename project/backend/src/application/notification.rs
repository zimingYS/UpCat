//! 通知用例编排：列表查询、标记已读、业务通知写入与全员广播。
//!
//! 分层职责：本层只做取数与**用户隔离**（`user_id` 一律取自认证上下文）；
//! 事务结果映射为统一 `AppError`，不实现 HTTP 细节。
//!
//! 业务通知统一走 [`NotificationService::notify`] / [`NotificationService::notify_role`]：
//! 先落库（离线也能看到），再向 `NotificationHub` 发一条定向事件（在线即时提示）。
//! 通知属于**副产物**：写入或推送失败只记日志，绝不让主业务（上架职位、审核简历）失败。

use std::sync::Arc;

use serde_json::{Value, json};
use uuid::Uuid;

use crate::domain::notification::{
    BroadcastSpec, NotificationDraft, NotificationFilter, NotificationListResult, NotificationRepo,
};
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::{AppError, ErrorCode};
use crate::infrastructure::realtime::{NotificationHub, RealtimeEvent};

/// 通知服务（用例编排）。
pub struct NotificationService {
    repo: Arc<dyn NotificationRepo>,
    hub: Arc<NotificationHub>,
}

impl NotificationService {
    pub fn new(repo: Arc<dyn NotificationRepo>, hub: Arc<NotificationHub>) -> Self {
        Self { repo, hub }
    }

    /// 查询当前用户的通知列表（恒以 `actor.user_id` 过滤）。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: NotificationFilter,
    ) -> Result<NotificationListResult, AppError> {
        self.repo
            .list_by_user(actor.user_id, &filter)
            .await
            .map_err(map_repo_error)
    }

    /// 当前用户未读数（WS 重连对账 / 连接建立时下发）。
    pub async fn unread_count(&self, actor: &CurrentUser) -> Result<i64, AppError> {
        self.repo
            .unread_count(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 给单个用户写通知并实时推送；失败只记日志，返回 `None`。
    ///
    /// `event_type` 是线上事件名（如 `resume.reviewed`），`payload` 是业务载荷；
    /// 前端收到后统一重拉 `/notifications`，不依赖 payload 做状态判断。
    pub async fn notify(
        &self,
        draft: NotificationDraft,
        event_type: &str,
        payload: Value,
    ) -> Option<Uuid> {
        let Some(user_id) = draft.user_id else {
            tracing::warn!(event = event_type, "定向通知缺少收件人，已跳过");
            return None;
        };
        match self.repo.create(&draft).await {
            Ok(id) => {
                self.hub
                    .publish(RealtimeEvent::to_user(user_id, event_type, payload));
                Some(id)
            }
            Err(err) => {
                tracing::warn!(error = ?err, event = event_type, %user_id, "写入通知失败，已忽略");
                None
            }
        }
    }

    /// 按角色群发（如职位上架 → 全体学生）：批量落库 + 逐个定向推送。
    ///
    /// 返回实际写入的通知条数；`draft.user_id` 在此路径下被忽略。
    pub async fn notify_role(
        &self,
        role: &str,
        draft: NotificationDraft,
        event_type: &str,
        payload: Value,
    ) -> usize {
        match self.repo.create_for_role(role, &draft).await {
            Ok(rows) => {
                for (user_id, _) in &rows {
                    self.hub.publish(RealtimeEvent::to_user(
                        *user_id,
                        event_type,
                        payload.clone(),
                    ));
                }
                rows.len()
            }
            Err(err) => {
                tracing::warn!(error = ?err, event = event_type, role, "按角色群发通知失败，已忽略");
                0
            }
        }
    }

    /// 全员广播（仅管理员）：写入通知流并返回触达账号数。
    ///
    /// 写库后发一条**全员**事件（不带收件人），在线客户端据此重拉列表。
    pub async fn broadcast(
        &self,
        actor: &CurrentUser,
        spec: BroadcastSpec,
    ) -> Result<i64, AppError> {
        if !actor
            .roles
            .iter()
            .any(|r| r.role == crate::domain::user::Role::Admin)
        {
            return Err(AppError::forbidden("仅管理员可发送全员通知"));
        }
        if spec.title.trim().is_empty() {
            return Err(AppError::validation("通知标题不能为空"));
        }
        let reached = self.repo.broadcast(&spec).await.map_err(map_repo_error)?;
        self.hub.publish(RealtimeEvent::broadcast(
            "notification.created",
            json!({
                "kind": "system",
                "scope": "broadcast",
                "title": spec.title,
                "content": spec.content,
                "link": spec.link,
            }),
        ));
        Ok(reached)
    }

    /// 标记单条通知已读；不存在/已读/越权 → 404（不泄露资源存在性）。
    ///
    /// 成功后向本人推 `unread.changed`，多标签页/多端角标同步。
    pub async fn mark_read(&self, id: Uuid, actor: &CurrentUser) -> Result<(), AppError> {
        let updated = self
            .repo
            .mark_read(id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if !updated {
            return Err(AppError::not_found("通知不存在"));
        }
        if let Ok(count) = self.repo.unread_count(actor.user_id).await {
            self.hub.publish(RealtimeEvent::to_user(
                actor.user_id,
                "unread.changed",
                json!({ "count": count }),
            ));
        }
        Ok(())
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "操作冲突"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

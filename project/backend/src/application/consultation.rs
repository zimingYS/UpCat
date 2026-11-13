//! 师生咨询用例编排。
//!
//! 职责边界：
//! - 权限：只允许 `student` / `teacher`；参与者校验由仓储的 SQL 条件兜底，
//!   本层只做「角色准入 + 参数校验 + 状态机」。
//! - 推送：消息落库后向**对方**推 `chat.message`（在线即时显示）；
//!   对方在该会话没有未读时，额外写一条站内通知（离线也能看到，且不会每条消息刷屏）。
//!
//! 与 AI 助手（`application::assistant`）无关：AI 走 SSE，本模块走 REST + WS 事件。

use std::sync::Arc;

use serde_json::json;
use uuid::Uuid;

use crate::application::notification::NotificationService;
use crate::domain::consultation::{
    ConsultationDetail, ConsultationMessage, ConsultationRepo, ConsultationSummary,
    MAX_MESSAGE_CHARS, MAX_MESSAGE_PAGE, MAX_SUBJECT_CHARS, TeacherOption,
};
use crate::domain::notification::NotificationDraft;
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::AppError;
use crate::infrastructure::realtime::{NotificationHub, RealtimeEvent};

/// 会话主题缺省值（学生只点「发起咨询」不填主题时）。
const DEFAULT_SUBJECT: &str = "就业咨询";
/// 站内通知里消息预览的截断长度。
const PREVIEW_CHARS: usize = 60;

pub struct ConsultationService {
    repo: Arc<dyn ConsultationRepo>,
    notification: Arc<NotificationService>,
    hub: Arc<NotificationHub>,
}

impl ConsultationService {
    pub fn new(
        repo: Arc<dyn ConsultationRepo>,
        notification: Arc<NotificationService>,
        hub: Arc<NotificationHub>,
    ) -> Self {
        Self {
            repo,
            notification,
            hub,
        }
    }

    /// 当前用户的会话列表（学生看「我咨询的老师」，教师看「咨询我的学生」）。
    pub async fn list(&self, actor: &CurrentUser) -> Result<Vec<ConsultationSummary>, AppError> {
        require_participant_role(actor)?;
        self.repo.list(actor.user_id).await.map_err(map_repo_error)
    }

    /// 可咨询教师列表（学生发起会话时选择）。
    pub async fn teachers(&self, actor: &CurrentUser) -> Result<Vec<TeacherOption>, AppError> {
        require_participant_role(actor)?;
        self.repo
            .teachers(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 学生发起咨询；同一教师已有进行中会话时直接复用，返回 `(会话 id, 是否新建)`。
    pub async fn create(
        &self,
        actor: &CurrentUser,
        teacher_id: Uuid,
        subject: Option<String>,
    ) -> Result<(Uuid, bool), AppError> {
        if !actor.is_student() {
            return Err(AppError::forbidden("仅学生可发起咨询"));
        }
        if teacher_id == actor.user_id {
            return Err(AppError::validation("不能向自己发起咨询"));
        }
        if let Some(existing) = self
            .repo
            .find_open(actor.user_id, teacher_id)
            .await
            .map_err(map_repo_error)?
        {
            return Ok((existing, false));
        }
        let subject = normalize_subject(subject)?;
        let id = self
            .repo
            .create(actor.user_id, teacher_id, &subject)
            .await
            .map_err(|err| match err {
                RepoError::NotFound => AppError::not_found("该教师不存在或已停用"),
                RepoError::Conflict => AppError::business_rule_violation("已有进行中的咨询会话"),
                other => map_repo_error(other),
            })?;
        Ok((id, true))
    }

    /// 会话详情：消息（时间升序）+ 对方未读；读取即把**本人**水位推到最新。
    pub async fn detail(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        limit: Option<i64>,
    ) -> Result<ConsultationDetail, AppError> {
        require_participant_role(actor)?;
        let mut session = self
            .repo
            .find(id, actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("会话不存在"))?;
        let peer_unread = self
            .repo
            .peer_unread(id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        let limit = limit.unwrap_or(MAX_MESSAGE_PAGE).clamp(1, MAX_MESSAGE_PAGE);
        let messages = self
            .repo
            .messages(id, limit)
            .await
            .map_err(map_repo_error)?;
        // 已读水位推进失败不影响本次读取（下次打开会再推一次）
        if let Err(err) = self.repo.touch_read(id, actor.user_id).await {
            tracing::warn!(error = ?err, %id, "推进咨询已读水位失败");
        }
        // 本次已标记已读，返回给前端的未读恒为 0，避免刚打开就显示红点
        session.unread = 0;
        Ok(ConsultationDetail {
            session,
            messages,
            peer_unread,
        })
    }

    /// 发送消息：落库 → 推对方 `chat.message` → 必要时补站内通知。
    pub async fn send(
        &self,
        actor: &CurrentUser,
        session_id: Uuid,
        body: &str,
    ) -> Result<ConsultationMessage, AppError> {
        require_participant_role(actor)?;
        let body = body.trim();
        if body.is_empty() {
            return Err(AppError::validation("消息内容不能为空"));
        }
        if body.chars().count() > MAX_MESSAGE_CHARS {
            return Err(AppError::validation(format!(
                "消息内容不能超过 {MAX_MESSAGE_CHARS} 字"
            )));
        }

        let session = self
            .repo
            .find(session_id, actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("会话不存在"))?;
        if session.status != "open" {
            return Err(AppError::business_rule_violation(
                "会话已结束，请重新发起咨询",
            ));
        }

        // 必须先于 append 统计：消息一旦写入，对方未读数就至少是 1
        let peer_unread = self
            .repo
            .peer_unread(session_id, actor.user_id)
            .await
            .map_err(map_repo_error)?;

        let message = self
            .repo
            .append(session_id, actor.user_id, body)
            .await
            .map_err(map_repo_error)?;

        let peer_id = if session.student_id == actor.user_id {
            session.teacher_id
        } else {
            session.student_id
        };
        let preview: String = body.chars().take(PREVIEW_CHARS).collect();
        let sender_name = message.sender_name.clone();
        // 对方没有未读时才写通知：连续对话只在「第一条」提醒，避免每条消息刷一条站内信
        let notified = peer_unread == 0;
        let peer_is_teacher = peer_id == session.teacher_id;
        let title = if peer_is_teacher {
            "学生发来新的咨询"
        } else {
            "老师回复了你的咨询"
        };
        let content = format!("{sender_name}：{preview}");
        // payload 同时带展示文案：前端 toast 直接渲染，不必自己拼中文
        let payload = json!({
            "session_id": session_id,
            "message_id": message.id,
            "sender_id": actor.user_id,
            "sender_name": sender_name,
            "preview": preview,
            "title": title,
            "content": content.clone(),
            "notified": notified,
        });

        if notified {
            let draft = NotificationDraft {
                user_id: Some(peer_id),
                kind: "chat".to_string(),
                title: title.to_string(),
                content,
                link: Some(
                    if peer_is_teacher {
                        "/teacher/chat"
                    } else {
                        "/consult"
                    }
                    .to_string(),
                ),
            };
            // notify 内部「先落库再定向推送」，失败只记日志
            self.notification
                .notify(draft, "chat.message", payload)
                .await;
        } else {
            self.hub
                .publish(RealtimeEvent::to_user(peer_id, "chat.message", payload));
        }

        Ok(message)
    }

    /// 结束会话（双方均可）；不存在按 404，已结束按业务规则拒绝。
    pub async fn close(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_participant_role(actor)?;
        // 先确认会话存在且属于自己，避免「不存在」与「已结束」混成同一个错误码
        let session = self
            .repo
            .find(id, actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("会话不存在"))?;
        if session.status != "open" {
            return Err(AppError::business_rule_violation("会话已结束"));
        }
        let closed = self
            .repo
            .close(id, actor.user_id)
            .await
            .map_err(map_repo_error)?;
        if closed {
            Ok(())
        } else {
            // 并发：另一个参与者在本次 find 与 close 之间关掉了会话
            Err(AppError::business_rule_violation("会话已结束"))
        }
    }
}

/// 咨询功能只对「学生 + 教师」开放；管理员走后台，不参与一对一咨询。
fn require_participant_role(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_student() || actor.is_teacher() {
        Ok(())
    } else {
        Err(AppError::forbidden("仅学生与教师可使用咨询功能"))
    }
}

fn normalize_subject(subject: Option<String>) -> Result<String, AppError> {
    let text = subject.unwrap_or_default();
    let text = text.trim();
    if text.is_empty() {
        return Ok(DEFAULT_SUBJECT.to_string());
    }
    if text.chars().count() > MAX_SUBJECT_CHARS {
        return Err(AppError::validation(format!(
            "咨询主题不能超过 {MAX_SUBJECT_CHARS} 字"
        )));
    }
    Ok(text.to_string())
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("已有进行中的咨询会话"),
        RepoError::NotFound => AppError::not_found("会话不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "consultation database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

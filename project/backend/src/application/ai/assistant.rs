//! 对话用例：会话管理 + 一轮问答的落库编排。
//!
//! 权限：会话一律按 `user_id` 归属隔离；越权与不存在都返回 404。
//! 落库时机：用户消息在调用 AI 之前写入，助手消息在事件流结束后写入，
//! 中途失败也保留用户提问与一条可读的失败回复（便于回看，不留"半截会话"）。

use std::sync::Arc;

use serde_json::Value;
use uuid::Uuid;

use crate::domain::chat::{
    AgentRunInsert, ChatFeedbackRecord, ChatMessageRecord, ChatRepo, ChatSessionRecord,
    HISTORY_LIMIT, MAX_CONTENT_CHARS, NewChatMessage, normalize_title,
};
use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 会话与消息用例。
pub struct AssistantService {
    repo: Arc<dyn ChatRepo>,
}

/// 一轮对话的准备结果：会话 + 供模型使用的历史。
pub struct PreparedTurn {
    pub session: ChatSessionRecord,
    pub history: Vec<ChatMessageRecord>,
}

impl AssistantService {
    pub fn new(repo: Arc<dyn ChatRepo>) -> Self {
        Self { repo }
    }

    pub async fn list_sessions(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<ChatSessionRecord>, AppError> {
        self.repo
            .list_sessions(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    pub async fn create_session(
        &self,
        actor: &CurrentUser,
        title: Option<&str>,
    ) -> Result<ChatSessionRecord, AppError> {
        let title = normalize_title(title.unwrap_or(""));
        self.repo
            .create_session(actor.user_id, &title)
            .await
            .map_err(map_repo_error)
    }

    pub async fn detail(
        &self,
        actor: &CurrentUser,
        session_id: Uuid,
    ) -> Result<(ChatSessionRecord, Vec<ChatMessageRecord>), AppError> {
        let session = self.owned_session(actor, session_id).await?;
        let messages = self
            .repo
            .messages(session_id, 200)
            .await
            .map_err(map_repo_error)?;
        Ok((session, messages))
    }

    pub async fn delete_session(
        &self,
        actor: &CurrentUser,
        session_id: Uuid,
    ) -> Result<(), AppError> {
        self.repo
            .delete_session(actor.user_id, session_id)
            .await
            .map_err(map_repo_error)
    }

    pub async fn clear_sessions(&self, actor: &CurrentUser) -> Result<u64, AppError> {
        self.repo
            .delete_all_sessions(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 当前用户的反馈列表（个人中心「反馈记录」）。
    pub async fn my_feedback(
        &self,
        actor: &CurrentUser,
        limit: i64,
    ) -> Result<Vec<ChatFeedbackRecord>, AppError> {
        self.repo
            .list_feedback(actor.user_id, limit.clamp(1, 100))
            .await
            .map_err(map_repo_error)
    }

    /// 全站反馈效果聚合（管理端「效果评估」面板，仅管理员）。
    pub async fn admin_feedback_stats(
        &self,
        actor: &CurrentUser,
    ) -> Result<crate::domain::chat::FeedbackStats, AppError> {
        if !actor.is_admin() {
            return Err(AppError::forbidden("仅管理员可查看效果评估"));
        }
        self.repo.feedback_stats().await.map_err(map_repo_error)
    }

    pub async fn feedback(
        &self,
        actor: &CurrentUser,
        message_id: Uuid,
        rating: &str,
        remark: Option<&str>,
    ) -> Result<(), AppError> {
        let rating = rating.trim();
        if !matches!(rating, "like" | "dislike") {
            return Err(AppError::validation("feedback 只能是 like 或 dislike"));
        }
        let remark = remark.unwrap_or("").trim();
        if remark.chars().count() > 500 {
            return Err(AppError::validation("反馈说明不能超过 500 字"));
        }
        self.repo
            .record_feedback(actor.user_id, message_id, rating, remark)
            .await
            .map_err(map_repo_error)
    }

    /// 动作确认前的归属校验：不能拿别人的 message_id 触发自己账号下的业务动作。
    pub async fn ensure_owned_assistant_message(
        &self,
        actor: &CurrentUser,
        message_id: Uuid,
    ) -> Result<(), AppError> {
        let owner = self
            .repo
            .assistant_message_owner(message_id)
            .await
            .map_err(map_repo_error)?;
        if owner == Some(actor.user_id) {
            Ok(())
        } else {
            Err(AppError::not_found("待确认消息不存在或无权操作"))
        }
    }

    /// 确认或取消后清掉卡片；失败只影响回显，不回滚已完成的业务动作。
    pub async fn clear_pending_action(&self, message_id: Uuid) {
        if let Err(err) = self.repo.clear_pending_action(message_id).await {
            tracing::warn!(error = ?err, %message_id, "failed to clear pending action");
        }
    }

    /// 准备一轮对话：校验输入 → 定位/创建会话 → 写用户消息 → 取历史。
    pub async fn prepare_turn(
        &self,
        actor: &CurrentUser,
        session_id: Option<Uuid>,
        content: &str,
    ) -> Result<PreparedTurn, AppError> {
        let content = validate_content(content)?;

        let mut session = match session_id {
            Some(id) => self.owned_session(actor, id).await?,
            None => self
                .repo
                .create_session(actor.user_id, &normalize_title(content))
                .await
                .map_err(map_repo_error)?,
        };

        // 前端会先建一个空的「新对话」再带着 session_id 发首条消息，
        // 因此这里补一次自动命名：只要该会话还没有任何消息，就用首条用户消息做标题。
        let auto_title = if session.message_count <= 0 {
            Some(normalize_title(content))
        } else {
            None
        };
        if let Some(title) = &auto_title {
            session.title = title.clone();
        }

        self.repo
            .append_message(&NewChatMessage {
                session_id: session.id,
                role: "user",
                content,
                citations: None,
                tokens: None,
                model: None,
                trace: None,
            })
            .await
            .map_err(map_repo_error)?;
        self.repo
            .touch_session(session.id, auto_title.as_deref(), 1)
            .await
            .map_err(map_repo_error)?;

        // 多取一条，把自己刚写入的这条排除在历史之外
        let mut recent = self
            .repo
            .messages(session.id, HISTORY_LIMIT + 1)
            .await
            .map_err(map_repo_error)?;
        if recent.last().is_some_and(|item| item.role == "user") {
            recent.pop();
        }

        Ok(PreparedTurn {
            session,
            history: recent,
        })
    }

    /// 写入助手回复（成功或失败文案都走这里，保证会话可回看）。
    pub async fn finish_turn(
        &self,
        session_id: Uuid,
        content: &str,
        citations: Option<Value>,
        model: Option<Value>,
        trace: Option<Value>,
    ) -> Result<ChatMessageRecord, AppError> {
        let message = self
            .repo
            .append_message(&NewChatMessage {
                session_id,
                role: "assistant",
                content,
                citations,
                tokens: None,
                model,
                trace,
            })
            .await
            .map_err(map_repo_error)?;
        self.repo
            .touch_session(session_id, None, 1)
            .await
            .map_err(map_repo_error)?;
        Ok(message)
    }

    /// 记账：一次运行一行 `agent_runs`（失败也记，便于监控页看到真实失败率）。
    #[allow(clippy::too_many_arguments)]
    pub async fn record_run(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        intent: Option<&str>,
        node_stats: Value,
        total_tokens: i32,
        total_cost_ms: i32,
        success: bool,
    ) -> RepoResult<()> {
        self.repo
            .record_run(&AgentRunInsert {
                session_id,
                user_id,
                intent,
                graph_version: "upcat-ai/1.4.0",
                node_stats,
                total_tokens,
                total_cost_ms,
                status: if success { "success" } else { "failed" },
            })
            .await
    }

    async fn owned_session(
        &self,
        actor: &CurrentUser,
        session_id: Uuid,
    ) -> Result<ChatSessionRecord, AppError> {
        self.repo
            .find_session(actor.user_id, session_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("会话不存在"))
    }
}

/// 输入校验：去空白后 1..=2000 字。
fn validate_content(raw: &str) -> Result<&str, AppError> {
    let content = raw.trim();
    if content.is_empty() {
        return Err(AppError::validation("提问内容不能为空"));
    }
    // NUL 等控制字符会让数据库 text 列报错 500（D-03），入口直接拒绝；
    // \n \r \t 是合法排版字符，放行。
    if content
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    {
        return Err(AppError::validation("提问包含不可见控制字符，请删除后重试"));
    }
    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(AppError::validation(format!(
            "提问不能超过 {MAX_CONTENT_CHARS} 字"
        )));
    }
    Ok(content)
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("会话数据冲突，请刷新后重试"),
        RepoError::NotFound => AppError::not_found("会话或消息不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "chat database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_rejects_blank() {
        assert!(validate_content("   \n ").is_err());
    }

    #[test]
    fn content_is_trimmed_and_capped() {
        assert_eq!(validate_content("  你好  ").unwrap(), "你好");
        let long = "字".repeat(MAX_CONTENT_CHARS + 1);
        assert!(validate_content(&long).is_err());
    }

    /// D-03 回归：NUL 等控制字符在入口拒绝，不再穿透到数据库 500。
    #[test]
    fn content_rejects_control_chars() {
        assert!(
            validate_content("hello\u{0}world").is_err(),
            "NUL must be rejected"
        );
        assert!(validate_content("a\u{7}b").is_err(), "BEL must be rejected");
        assert!(validate_content("a\u{1}b").is_err(), "SOH must be rejected");
    }

    /// 合法排版字符（换行/回车/制表）放行。
    #[test]
    fn content_allows_whitespace_typography() {
        assert!(validate_content("第一行\n第二行\t缩进\r").is_ok());
    }
}

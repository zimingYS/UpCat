//! 对话仓储（sqlx）：会话、消息、智能体运行与反馈。
//!
//! 所有查询都带 `user_id` 归属条件，越权访问表现为 `404` 而不是 `403`——
//! 不向调用方泄露"这个会话存在但不属于你"。

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::chat::{
    AgentRunInsert, ChatFeedbackRecord, ChatMessageRecord, ChatRepo, ChatSessionRecord,
    FeedbackDayCount, FeedbackRemarkCount, FeedbackStats, NewChatMessage,
};
use crate::domain::ports::{RepoError, RepoResult};

/// 会话仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxChatRepo {
    pool: Option<PgPool>,
}

impl SqlxChatRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        _ => RepoError::Database(err.to_string()),
    }
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    title: String,
    message_count: i32,
    last_time: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl From<SessionRow> for ChatSessionRecord {
    fn from(row: SessionRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            message_count: row.message_count,
            last_time: row.last_time,
            created_at: row.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct MessageRow {
    id: Uuid,
    role: String,
    content: String,
    citations: Option<Value>,
    model: Option<Value>,
    trace: Option<Value>,
    /// 左连接带回的当前反馈（新写入的消息恒为 NULL）。
    feedback: Option<String>,
    feedback_reason: Option<String>,
    created_at: DateTime<Utc>,
}

impl From<MessageRow> for ChatMessageRecord {
    fn from(row: MessageRow) -> Self {
        Self {
            id: row.id,
            role: row.role,
            content: row.content,
            citations: row.citations,
            model: row.model,
            trace: row.trace,
            feedback: row.feedback,
            feedback_reason: row.feedback_reason,
            created_at: row.created_at,
        }
    }
}

const LIST_SESSIONS_SQL: &str = "SELECT id, title, message_count, last_time, created_at \
     FROM chat_sessions WHERE user_id = $1 ORDER BY last_time DESC LIMIT 50";

const CREATE_SESSION_SQL: &str = "INSERT INTO chat_sessions (user_id, title) VALUES ($1, $2) \
     RETURNING id, title, message_count, last_time, created_at";

const FIND_SESSION_SQL: &str = "SELECT id, title, message_count, last_time, created_at \
     FROM chat_sessions WHERE id = $1 AND user_id = $2";

const DELETE_SESSION_SQL: &str = "DELETE FROM chat_sessions WHERE id = $1 AND user_id = $2";

const DELETE_ALL_SQL: &str = "DELETE FROM chat_sessions WHERE user_id = $1";

/// 历史消息带上反馈状态：刷新页面后点赞/点踩不回退成未评价。
/// UPSERT_FEEDBACK_SQL 已保证只有会话本人能写反馈，LATERAL 取最新一条即可。
const MESSAGES_SQL: &str = "SELECT m.id, m.role, m.content, m.citations, m.model, m.trace, \
            f.rating AS feedback, f.remark AS feedback_reason, m.created_at \
     FROM chat_messages m \
     LEFT JOIN LATERAL ( \
         SELECT rating, remark FROM chat_feedbacks WHERE message_id = m.id \
         ORDER BY updated_at DESC LIMIT 1 \
     ) f ON TRUE \
     WHERE m.session_id = $1 ORDER BY m.created_at DESC LIMIT $2";

const APPEND_MESSAGE_SQL: &str = "INSERT INTO chat_messages (session_id, role, content, citations, tokens, model, trace) \
     VALUES ($1, $2, $3, $4, $5, $6, $7) \
     RETURNING id, role, content, citations, model, trace, \
               NULL::text AS feedback, NULL::text AS feedback_reason, created_at";

/// 动作确认时校验：message_id 必须是当前用户会话里的助手消息。
const ASSISTANT_MESSAGE_OWNER_SQL: &str = "SELECT s.user_id FROM chat_messages m \
     JOIN chat_sessions s ON s.id = m.session_id \
     WHERE m.id = $1 AND m.role = 'assistant'";

/// `trace` 是 jsonb：`- 'pending_action'` 只删这一个键，其余轨迹不受影响。
const CLEAR_PENDING_ACTION_SQL: &str = "UPDATE chat_messages \
     SET trace = COALESCE(trace, '{}'::jsonb) - 'pending_action' WHERE id = $1";

const TOUCH_SESSION_SQL: &str = "UPDATE chat_sessions SET message_count = message_count + $2, \
            last_time = now(), title = COALESCE($3::text, title) WHERE id = $1";

const RECORD_RUN_SQL: &str = "INSERT INTO agent_runs \
        (session_id, user_id, intent, graph_version, node_stats, total_tokens, total_cost_ms, status) \
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)";

/// 反馈 upsert：`WHERE EXISTS` 同时完成归属校验（只能评价自己的助手消息），
/// 冲突时更新，保证「一条消息一人一票」。
const UPSERT_FEEDBACK_SQL: &str = "INSERT INTO chat_feedbacks (user_id, message_id, rating, remark) \
     SELECT $1, $2, $3, $4 \
     WHERE EXISTS ( \
         SELECT 1 FROM chat_messages m \
         JOIN chat_sessions s ON s.id = m.session_id \
         WHERE m.id = $2 AND s.user_id = $1 AND m.role = 'assistant' \
     ) \
     ON CONFLICT (message_id, user_id) DO UPDATE \
     SET rating = EXCLUDED.rating, remark = EXCLUDED.remark, updated_at = now()";

#[async_trait::async_trait]
impl ChatRepo for SqlxChatRepo {
    async fn feedback_stats(&self) -> RepoResult<FeedbackStats> {
        let pool = pool_or_unavailable(&self.pool)?;

        // 总量与满意率
        let (total, likes): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*), COUNT(*) FILTER (WHERE rating = 'like') FROM chat_feedbacks",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        // 近 7 / 30 天反馈量
        let (last_7d, last_30d): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE created_at >= now() - interval '7 days'), \
                    COUNT(*) FILTER (WHERE created_at >= now() - interval '30 days') \
             FROM chat_feedbacks",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        // 近 30 天按天趋势（零值日期补齐，前端折线不断档）
        let daily_rows: Vec<(String, i64, i64)> = sqlx::query_as(
            "SELECT to_char(d, 'YYYY-MM-DD') AS day, \
                    COUNT(cf.id) FILTER (WHERE cf.rating = 'like') AS likes, \
                    COUNT(cf.id) FILTER (WHERE cf.rating = 'dislike') AS dislikes \
             FROM generate_series((now() - interval '29 days')::date, now()::date, interval '1 day') AS d \
             LEFT JOIN chat_feedbacks cf ON cf.created_at::date = d \
             GROUP BY d ORDER BY d",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        // 差评原因 Top10（remark 非空）
        let remark_rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT remark, COUNT(*) AS count FROM chat_feedbacks \
             WHERE rating = 'dislike' AND remark <> '' \
             GROUP BY remark ORDER BY count DESC, remark LIMIT 10",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let dislikes = total - likes;
        let satisfaction = if total > 0 {
            likes as f64 / total as f64
        } else {
            0.0
        };
        Ok(FeedbackStats {
            total,
            likes,
            dislikes,
            satisfaction,
            last_7d,
            last_30d,
            daily: daily_rows
                .into_iter()
                .map(|(day, likes, dislikes)| FeedbackDayCount {
                    day,
                    likes,
                    dislikes,
                })
                .collect(),
            top_remarks: remark_rows
                .into_iter()
                .map(|(remark, count)| FeedbackRemarkCount { remark, count })
                .collect(),
        })
    }

    async fn list_sessions(&self, user_id: Uuid) -> RepoResult<Vec<ChatSessionRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, SessionRow>(LIST_SESSIONS_SQL)
            .bind(user_id)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ChatSessionRecord::from).collect())
    }

    async fn create_session(&self, user_id: Uuid, title: &str) -> RepoResult<ChatSessionRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, SessionRow>(CREATE_SESSION_SQL)
            .bind(user_id)
            .bind(title)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.into())
    }

    async fn find_session(
        &self,
        user_id: Uuid,
        session_id: Uuid,
    ) -> RepoResult<Option<ChatSessionRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, SessionRow>(FIND_SESSION_SQL)
            .bind(session_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(ChatSessionRecord::from))
    }

    async fn delete_session(&self, user_id: Uuid, session_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(DELETE_SESSION_SQL)
            .bind(session_id)
            .bind(user_id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn delete_all_sessions(&self, user_id: Uuid) -> RepoResult<u64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(DELETE_ALL_SQL)
            .bind(user_id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(result.rows_affected())
    }

    async fn list_feedback(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<ChatFeedbackRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                Option<String>,
                String,
                String,
                Option<String>,
                chrono::DateTime<chrono::Utc>,
            ),
        >(
            "SELECT cf.message_id, m.session_id, s.title, cf.rating, cf.remark, \
                LEFT(m.content, 120), cf.created_at \
             FROM chat_feedbacks cf \
             JOIN chat_messages m ON m.id = cf.message_id \
             JOIN chat_sessions s ON s.id = m.session_id \
             WHERE cf.user_id = $1 \
             ORDER BY cf.updated_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|row| ChatFeedbackRecord {
                message_id: row.0,
                session_id: row.1,
                session_title: row.2,
                rating: row.3,
                remark: row.4,
                content_preview: row.5,
                created_at: row.6,
            })
            .collect())
    }

    async fn messages(&self, session_id: Uuid, limit: i64) -> RepoResult<Vec<ChatMessageRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut rows = sqlx::query_as::<_, MessageRow>(MESSAGES_SQL)
            .bind(session_id)
            .bind(limit)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        // SQL 按倒序取最近 N 条，这里翻回升序（前端与模型都按时间正序消费）
        rows.reverse();
        Ok(rows.into_iter().map(ChatMessageRecord::from).collect())
    }

    async fn append_message(&self, message: &NewChatMessage<'_>) -> RepoResult<ChatMessageRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, MessageRow>(APPEND_MESSAGE_SQL)
            .bind(message.session_id)
            .bind(message.role)
            .bind(message.content)
            .bind(message.citations.as_ref())
            .bind(message.tokens)
            .bind(message.model.as_ref())
            .bind(message.trace.as_ref())
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.into())
    }

    async fn touch_session(
        &self,
        session_id: Uuid,
        title: Option<&str>,
        inc: i32,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(TOUCH_SESSION_SQL)
            .bind(session_id)
            .bind(inc)
            .bind(title)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn record_run(&self, run: &AgentRunInsert<'_>) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(RECORD_RUN_SQL)
            .bind(run.session_id)
            .bind(run.user_id)
            .bind(run.intent)
            .bind(run.graph_version)
            .bind(&run.node_stats)
            .bind(run.total_tokens)
            .bind(run.total_cost_ms)
            .bind(run.status)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(())
    }

    async fn record_feedback(
        &self,
        user_id: Uuid,
        message_id: Uuid,
        rating: &str,
        remark: &str,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(UPSERT_FEEDBACK_SQL)
            .bind(user_id)
            .bind(message_id)
            .bind(rating)
            .bind(remark)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            // 消息不存在 / 不属于该用户 / 不是助手消息，统一按 404 处理
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn assistant_message_owner(&self, message_id: Uuid) -> RepoResult<Option<Uuid>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (Uuid,)>(ASSISTANT_MESSAGE_OWNER_SQL)
            .bind(message_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(|item| item.0))
    }

    async fn clear_pending_action(&self, message_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(CLEAR_PENDING_ACTION_SQL)
            .bind(message_id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(())
    }

    async fn recent_questions(&self, user_id: Uuid, limit: i64) -> RepoResult<Vec<String>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT m.content FROM chat_messages m \
             JOIN chat_sessions s ON s.id = m.session_id \
             WHERE s.user_id = $1 AND m.role = 'user' \
             ORDER BY m.created_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        // 裁到 80 字：推荐只需要"主题"，不需要完整长问题
        Ok(rows
            .into_iter()
            .map(|(content,)| -> String { content.trim().chars().take(80).collect() })
            .filter(|content: &String| !content.is_empty())
            .collect())
    }
}

//! 师生咨询仓储实现（sqlx 运行时 API）。
//!
//! 两张表：`consultations`（会话 + 双向已读水位）与 `consultation_messages`（纯文本消息）。
//! 未读数不落计数器，而是查询时按「对方发来且晚于我的水位」聚合，
//! 因此多端并发、重试、重放都不会漂移。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::consultation::{
    ConsultationMessage, ConsultationRepo, ConsultationSummary, MAX_SESSION_LIST, TeacherOption,
};
use crate::domain::ports::{RepoError, RepoResult};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        // 部分唯一索引（一对师生仅一个 open 会话）冲突 → 上游按「已有会话」处理
        sqlx::Error::Database(db) if db.constraint() == Some("uq_consultations_open") => {
            RepoError::Conflict
        }
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

/// 列表/详情共用 SQL：`$1` 恒为「当前请求者」的 uuid，用于计算**本视角**未读数；
/// `$2` 为可选的会话 id（`NULL` 表示列表，非空表示单条），`$3` 为条数上限。
///
/// 一条常量 SQL 同时服务列表与详情：sqlx 0.9 要求 SQL 为 `&'static str`，
/// 用「可选参数」代替字符串拼接，既满足约束也避免动态 SQL 注入面。
///
/// 未读判定：消息不是自己发的，且晚于自己这一侧的水位。
/// `CASE` 里按「我是不是学生」选水位列，因此同一 SQL 对学生、教师都成立。
const SUMMARY_SQL: &str = "\
SELECT c.id, c.student_id, c.teacher_id, c.subject, c.status, \
       c.last_message_at, c.last_message_preview, c.created_at, \
       COALESCE(su.display_name, su.username) AS student_name, \
       su.avatar_url AS student_avatar, \
       COALESCE(tu.display_name, tu.username) AS teacher_name, \
       tu.avatar_url AS teacher_avatar, \
       sp.student_no, sp.grade, sp.major, sp.college, \
       (SELECT rr.comment FROM resume_reviews rr \
          JOIN resumes r ON r.id = rr.resume_id \
         WHERE r.student_id = c.student_id AND btrim(rr.comment) <> '' \
         ORDER BY rr.created_at DESC LIMIT 1) AS latest_review_comment, \
       (SELECT COUNT(*) FROM consultation_messages m \
         WHERE m.consultation_id = c.id \
           AND m.sender_id <> $1 \
           AND m.created_at > CASE WHEN $1 = c.student_id \
                                   THEN c.student_read_at ELSE c.teacher_read_at END) AS unread \
FROM consultations c \
JOIN users su ON su.id = c.student_id \
JOIN users tu ON tu.id = c.teacher_id \
LEFT JOIN student_profiles sp ON sp.user_id = c.student_id \
WHERE (c.student_id = $1 OR c.teacher_id = $1) \
  AND ($2::uuid IS NULL OR c.id = $2) \
ORDER BY c.last_message_at DESC LIMIT $3";

#[derive(sqlx::FromRow)]
struct SummaryRow {
    id: Uuid,
    student_id: Uuid,
    teacher_id: Uuid,
    subject: String,
    status: String,
    last_message_at: DateTime<Utc>,
    last_message_preview: String,
    created_at: DateTime<Utc>,
    student_name: String,
    student_avatar: Option<String>,
    teacher_name: String,
    teacher_avatar: Option<String>,
    student_no: Option<String>,
    grade: Option<String>,
    major: Option<String>,
    college: Option<String>,
    latest_review_comment: Option<String>,
    unread: i64,
}

impl SummaryRow {
    fn into_summary(self) -> ConsultationSummary {
        ConsultationSummary {
            id: self.id,
            student_id: self.student_id,
            student_name: self.student_name,
            student_avatar: self.student_avatar,
            teacher_id: self.teacher_id,
            teacher_name: self.teacher_name,
            teacher_avatar: self.teacher_avatar,
            subject: self.subject,
            status: self.status,
            last_message_at: self.last_message_at,
            last_message_preview: self.last_message_preview,
            unread: self.unread,
            created_at: self.created_at,
            student_no: self.student_no,
            grade: self.grade,
            major: self.major,
            college: self.college,
            latest_review_comment: self.latest_review_comment,
        }
    }
}

#[derive(sqlx::FromRow)]
struct MessageRow {
    id: Uuid,
    consultation_id: Uuid,
    sender_id: Uuid,
    sender_name: String,
    sender_avatar: Option<String>,
    body: String,
    created_at: DateTime<Utc>,
}

impl MessageRow {
    fn into_message(self) -> ConsultationMessage {
        ConsultationMessage {
            id: self.id,
            consultation_id: self.consultation_id,
            sender_id: self.sender_id,
            sender_name: self.sender_name,
            sender_avatar: self.sender_avatar,
            body: self.body,
            created_at: self.created_at,
        }
    }
}

/// 咨询仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxConsultationRepo {
    pool: Option<PgPool>,
}

impl SqlxConsultationRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ConsultationRepo for SqlxConsultationRepo {
    async fn list(&self, me: Uuid) -> RepoResult<Vec<ConsultationSummary>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, SummaryRow>(SUMMARY_SQL)
            .bind(me)
            .bind(None::<Uuid>)
            .bind(MAX_SESSION_LIST)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(SummaryRow::into_summary).collect())
    }

    async fn find(&self, id: Uuid, me: Uuid) -> RepoResult<Option<ConsultationSummary>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 参与者条件写进 SQL：非参与者拿到的就是 None，天然不泄露会话是否存在
        let row = sqlx::query_as::<_, SummaryRow>(SUMMARY_SQL)
            .bind(me)
            .bind(Some(id))
            .bind(1_i64)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(SummaryRow::into_summary))
    }

    async fn peer_unread(&self, id: Uuid, me: Uuid) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 我发出、且晚于对方水位的条数 = 对方未读
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM consultation_messages m \
             JOIN consultations c ON c.id = m.consultation_id \
             WHERE c.id = $1 AND m.sender_id = $2 \
               AND m.created_at > CASE WHEN $2 = c.student_id \
                                       THEN c.teacher_read_at ELSE c.student_read_at END",
        )
        .bind(id)
        .bind(me)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(count)
    }

    async fn messages(&self, id: Uuid, limit: i64) -> RepoResult<Vec<ConsultationMessage>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 先取最近 N 条（倒序，走索引），再在内存里翻转成时间升序
        let rows = sqlx::query_as::<_, MessageRow>(
            "SELECT m.id, m.consultation_id, m.sender_id, \
                    COALESCE(u.display_name, u.username) AS sender_name, u.avatar_url AS sender_avatar, \
                    m.body, m.created_at \
             FROM consultation_messages m \
             JOIN users u ON u.id = m.sender_id \
             WHERE m.consultation_id = $1 \
             ORDER BY m.created_at DESC LIMIT $2",
        )
        .bind(id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        let mut items: Vec<ConsultationMessage> =
            rows.into_iter().map(MessageRow::into_message).collect();
        items.reverse();
        Ok(items)
    }

    async fn find_open(&self, student_id: Uuid, teacher_id: Uuid) -> RepoResult<Option<Uuid>> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_scalar(
            "SELECT id FROM consultations \
             WHERE student_id = $1 AND teacher_id = $2 AND status = 'open'",
        )
        .bind(student_id)
        .bind(teacher_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
    }

    async fn create(&self, student_id: Uuid, teacher_id: Uuid, subject: &str) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        // `INSERT ... SELECT ... WHERE EXISTS`：收件人必须是启用中的教师，
        // 否则零行返回 → 上游 404，避免把会话挂到学生或已禁用账号上
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO consultations (student_id, teacher_id, subject) \
             SELECT $1, $2, $3 \
             WHERE EXISTS (SELECT 1 FROM users \
                            WHERE id = $2 AND role = 'teacher' AND status = 'active') \
             RETURNING id",
        )
        .bind(student_id)
        .bind(teacher_id)
        .bind(subject)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        id.ok_or(RepoError::NotFound)
    }

    async fn append(
        &self,
        id: Uuid,
        sender_id: Uuid,
        body: &str,
    ) -> RepoResult<ConsultationMessage> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 一条语句完成「插消息 + 刷新会话最后消息 + 推进发送者水位」：
        // 发送者自己发的消息当然算已读，水位推到这条消息的时间，避免自己给自己算未读。
        let row: Option<MessageRow> = sqlx::query_as::<_, MessageRow>(
            "WITH ins AS ( \
                 INSERT INTO consultation_messages (consultation_id, sender_id, body) \
                 VALUES ($1, $2, $3) \
                 RETURNING id, consultation_id, sender_id, body, created_at \
             ), upd AS ( \
                 UPDATE consultations c \
                    SET last_message_at = ins.created_at, \
                        last_message_preview = left(ins.body, 120), \
                        student_read_at = CASE WHEN $2 = c.student_id \
                                               THEN ins.created_at ELSE c.student_read_at END, \
                        teacher_read_at = CASE WHEN $2 = c.teacher_id \
                                               THEN ins.created_at ELSE c.teacher_read_at END \
                   FROM ins WHERE c.id = ins.consultation_id \
                 RETURNING c.id \
             ) \
             SELECT ins.id, ins.consultation_id, ins.sender_id, \
                    COALESCE(u.display_name, u.username) AS sender_name, u.avatar_url AS sender_avatar, \
                    ins.body, ins.created_at \
             FROM ins JOIN users u ON u.id = ins.sender_id",
        )
        .bind(id)
        .bind(sender_id)
        .bind(body)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        row.map(MessageRow::into_message).ok_or(RepoError::NotFound)
    }

    async fn touch_read(&self, id: Uuid, me: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        // GREATEST 保证水位只前进：并发下晚到的「已读」不会把水位拉回去
        sqlx::query(
            "UPDATE consultations \
                SET student_read_at = CASE WHEN student_id = $2 \
                                           THEN GREATEST(student_read_at, now()) \
                                           ELSE student_read_at END, \
                    teacher_read_at = CASE WHEN teacher_id = $2 \
                                           THEN GREATEST(teacher_read_at, now()) \
                                           ELSE teacher_read_at END \
              WHERE id = $1 AND (student_id = $2 OR teacher_id = $2)",
        )
        .bind(id)
        .bind(me)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn close(&self, id: Uuid, me: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let done = sqlx::query(
            "UPDATE consultations SET status = 'closed' \
             WHERE id = $1 AND (student_id = $2 OR teacher_id = $2) AND status = 'open'",
        )
        .bind(id)
        .bind(me)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(done.rows_affected() > 0)
    }

    async fn teachers(&self, me: Uuid) -> RepoResult<Vec<TeacherOption>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 指导老师排在最前（学生发起咨询时默认想到自己的老师），其余按姓名排序。
        let rows: Vec<(Uuid, String, Option<String>, bool)> = sqlx::query_as(
            "SELECT t.id, COALESCE(t.display_name, t.username), t.avatar_url, \
                    (t.id = (SELECT s.advisor_id FROM users s WHERE s.id = $1)) AS is_advisor \
             FROM users t \
             WHERE t.role = 'teacher' AND t.status = 'active' \
             ORDER BY is_advisor DESC, t.username",
        )
        .bind(me)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(id, name, avatar_url, is_advisor)| TeacherOption {
                id,
                name,
                college: None,
                avatar_url,
                is_advisor,
            })
            .collect())
    }
}

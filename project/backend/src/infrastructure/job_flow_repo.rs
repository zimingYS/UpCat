//! 招聘流转 SQLx 仓储：投递 / 面试 / Offer。

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::job_flow::{
    ApplicationRecord, FlowSummary, InterviewRecord, JobFlowRepo, NewApplication, OfferRecord,
};
use crate::domain::ports::{RepoError, RepoResult};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        _ => RepoError::Database(err.to_string()),
    }
}

#[derive(Clone)]
pub struct SqlxJobFlowRepo {
    pool: Option<PgPool>,
}

impl SqlxJobFlowRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

type AppRow = (
    Uuid,
    Uuid,
    String,
    String,
    Uuid,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    DateTime<Utc>,
    DateTime<Utc>,
);

fn app_row_to_record(row: AppRow) -> ApplicationRecord {
    let (
        id,
        job_id,
        job_title,
        company,
        student_id,
        student_name,
        student_no,
        major,
        resume_title,
        status,
        cover_letter,
        last_remark,
        created_at,
        updated_at,
    ) = row;
    ApplicationRecord {
        id,
        job_id,
        job_title,
        company,
        student_id,
        student_name,
        student_no,
        major,
        resume_title,
        status,
        cover_letter,
        last_remark,
        created_at,
        updated_at,
    }
}

/// 投递计数 SQL（WHERE 与 `APP_LIST_SQL` 保持一致）。
const APP_COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM applications a \
   JOIN jobs j ON j.id = a.job_id \
   JOIN users u ON u.id = a.student_id \
   WHERE ($1::uuid IS NULL OR a.job_id = $1) \
     AND ($2::text IS NULL OR a.status = $2) \
     AND ($3::text IS NULL OR u.username ILIKE '%' || $3 || '%' \
          OR u.display_name ILIKE '%' || $3 || '%' \
          OR j.title ILIKE '%' || $3 || '%' \
          OR j.company ILIKE '%' || $3 || '%')";

/// 投递列表 SQL（WHERE 与 `APP_COUNT_SQL` 保持一致）。
const APP_LIST_SQL: &str = "SELECT a.id, a.job_id, j.title, j.company, \
        a.student_id, COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
        sp.student_no, sp.major, r.title AS resume_title, a.status, a.cover_letter, \
        (SELECT ev.payload ->> 'remark' FROM application_events ev \
          WHERE ev.application_id = a.id ORDER BY ev.created_at DESC LIMIT 1) AS last_remark, \
        a.created_at, a.updated_at \
 FROM applications a \
 JOIN jobs j ON j.id = a.job_id \
 JOIN users u ON u.id = a.student_id \
 LEFT JOIN student_profiles sp ON sp.user_id = a.student_id \
 LEFT JOIN resumes r ON r.id = a.resume_id \
 WHERE ($1::uuid IS NULL OR a.job_id = $1) \
   AND ($2::text IS NULL OR a.status = $2) \
   AND ($3::text IS NULL OR u.username ILIKE '%' || $3 || '%' \
        OR u.display_name ILIKE '%' || $3 || '%' \
        OR j.title ILIKE '%' || $3 || '%' \
        OR j.company ILIKE '%' || $3 || '%') \
 ORDER BY a.updated_at DESC LIMIT $4 OFFSET $5";

#[async_trait::async_trait]
impl JobFlowRepo for SqlxJobFlowRepo {
    async fn list_applications(
        &self,
        job_id: Option<Uuid>,
        status: Option<String>,
        keyword: Option<String>,
        limit: i64,
        offset: i64,
    ) -> RepoResult<(Vec<ApplicationRecord>, i64)> {
        let pool = pool_or_unavailable(&self.pool)?;

        let total: i64 = sqlx::query_scalar(APP_COUNT_SQL)
            .bind(job_id)
            .bind(status.as_deref())
            .bind(keyword.as_deref())
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;

        if total == 0 {
            return Ok((Vec::new(), 0));
        }

        let rows = sqlx::query_as::<_, AppRow>(APP_LIST_SQL)
            .bind(job_id)
            .bind(status.as_deref())
            .bind(keyword.as_deref())
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok((rows.into_iter().map(app_row_to_record).collect(), total))
    }

    async fn set_application_status(
        &self,
        id: Uuid,
        status: &str,
        operator_id: Uuid,
        remark: Option<&str>,
    ) -> RepoResult<Option<(Uuid, String, String)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let current: Option<(String, Uuid, String)> = sqlx::query_as(
            "SELECT a.status, a.student_id, j.title \
             FROM applications a JOIN jobs j ON j.id = a.job_id \
             WHERE a.id = $1 FOR UPDATE",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let Some((old_status, student_id, job_title)) = current else {
            return Ok(None);
        };
        if old_status == status {
            tx.rollback().await.map_err(map_db_error)?;
            return Ok(Some((student_id, job_title, old_status)));
        }

        sqlx::query("UPDATE applications SET status = $2, updated_at = now() WHERE id = $1")
            .bind(id)
            .bind(status)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        sqlx::query(
            "INSERT INTO application_events (application_id, from_status, to_status, operator_id, payload) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id)
        .bind(&old_status)
        .bind(status)
        .bind(operator_id)
        .bind(serde_json::json!({ "remark": remark }))
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(Some((student_id, job_title, old_status)))
    }

    async fn list_offers(&self, limit: i64) -> RepoResult<Vec<OfferRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(
            Uuid,
            Uuid,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            String,
            Option<DateTime<Utc>>,
            Option<DateTime<Utc>>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT o.id, o.application_id, j.title, j.company, \
                    COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
                    o.position, o.salary, o.status, o.expires_at, o.responded_at, o.created_at \
             FROM offers o \
             JOIN applications a ON a.id = o.application_id \
             JOIN jobs j ON j.id = a.job_id \
             JOIN users u ON u.id = a.student_id \
             ORDER BY o.created_at DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    id,
                    application_id,
                    job_title,
                    company,
                    student_name,
                    position,
                    salary,
                    status,
                    expires_at,
                    responded_at,
                    created_at,
                )| {
                    OfferRecord {
                        id,
                        application_id,
                        job_title,
                        company,
                        student_name,
                        position,
                        salary,
                        status,
                        expires_at,
                        responded_at,
                        created_at,
                    }
                },
            )
            .collect())
    }

    async fn list_interviews(&self, limit: i64) -> RepoResult<Vec<InterviewRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(
            Uuid,
            Uuid,
            String,
            String,
            String,
            i32,
            Option<DateTime<Utc>>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
        )> = sqlx::query_as(
            "SELECT iv.id, iv.application_id, j.title, j.company, \
                    COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
                    iv.round, iv.scheduled_at, iv.mode, iv.location, iv.meeting_url, iv.status \
             FROM interviews iv \
             JOIN applications a ON a.id = iv.application_id \
             JOIN jobs j ON j.id = a.job_id \
             JOIN users u ON u.id = a.student_id \
             ORDER BY iv.scheduled_at DESC NULLS LAST, iv.round DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    id,
                    application_id,
                    job_title,
                    company,
                    student_name,
                    round,
                    scheduled_at,
                    mode,
                    location,
                    meeting_url,
                    status,
                )| {
                    InterviewRecord {
                        id,
                        application_id,
                        job_title,
                        company,
                        student_name,
                        round,
                        scheduled_at,
                        mode,
                        location,
                        meeting_url,
                        status,
                    }
                },
            )
            .collect())
    }

    async fn flow_summary(&self) -> RepoResult<FlowSummary> {
        let pool = pool_or_unavailable(&self.pool)?;
        let (submitted, screening, interview, offer, accepted, rejected): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE status = 'submitted'), \
                    COUNT(*) FILTER (WHERE status = 'screening'), \
                    COUNT(*) FILTER (WHERE status = 'interview'), \
                    COUNT(*) FILTER (WHERE status = 'offer'), \
                    COUNT(*) FILTER (WHERE status = 'accepted'), \
                    COUNT(*) FILTER (WHERE status = 'rejected') \
             FROM applications",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(FlowSummary {
            submitted,
            screening,
            interview,
            offer,
            accepted,
            rejected,
        })
    }

    async fn create_application(
        &self,
        student_id: Uuid,
        input: &NewApplication,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 只允许投递已发布职位
        let job_status: Option<String> =
            sqlx::query_scalar("SELECT status FROM jobs WHERE id = $1 FOR UPDATE")
                .bind(input.job_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        let Some(status) = job_status else {
            return Err(RepoError::NotFound);
        };
        if status != "published" {
            return Err(RepoError::NotFound);
        }

        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO applications (job_id, student_id, resume_id, status, cover_letter) \
             VALUES ($1, $2, $3, 'submitted', $4) \
             RETURNING id",
        )
        .bind(input.job_id)
        .bind(student_id)
        .bind(input.resume_id)
        .bind(input.cover_letter.as_deref())
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| {
            // 活跃唯一索引（status <> 'withdrawn'）命中 → 重复投递
            if matches!(err, sqlx::Error::Database(ref db) if db.code().as_deref() == Some("23505"))
            {
                RepoError::Conflict
            } else {
                map_db_error(err)
            }
        })?;

        sqlx::query(
            "INSERT INTO application_events (application_id, from_status, to_status, operator_id, payload) \
             VALUES ($1, NULL, 'submitted', $2, $3)",
        )
        .bind(id)
        .bind(student_id)
        .bind(serde_json::json!({ "remark": "学生提交投递" }))
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(id)
    }
}

//! 招聘流转 SQLx 仓储：投递 / 面试 / Offer。

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::job_flow::{
    ApplicationRecord, FlowSummary, InterviewRecord, JobFlowRepo, NewApplication, OfferRecord,
};
use crate::domain::matching::match_snapshot;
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
    // 公司头像（同公司共享）
    Option<String>,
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
        company_logo,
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
        company_logo,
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
          OR j.company ILIKE '%' || $3 || '%') \
     AND ($4::uuid IS NULL OR j.publisher_id = $4)";

/// 投递列表 SQL（WHERE 与 `APP_COUNT_SQL` 保持一致）。
const APP_LIST_SQL: &str = "SELECT a.id, a.job_id, j.title, j.company, j.company_logo, \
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
   AND ($4::uuid IS NULL OR j.publisher_id = $4) \
 ORDER BY a.updated_at DESC LIMIT $5 OFFSET $6";

// ---------------------------------------------------------------------------
// 学生端（本人视角）查询与操作
// ---------------------------------------------------------------------------

const MY_INTERVIEW_LIST_SQL: &str = "SELECT iv.id, iv.application_id, j.title, j.company, j.company_logo, \
    '' AS student_name, \
    iv.round, iv.scheduled_at, iv.mode, iv.location, iv.meeting_url, iv.status, \
    iv.reschedule_note, iv.reschedule_requested_at \
 FROM interviews iv \
 JOIN applications a ON a.id = iv.application_id \
 JOIN jobs j ON j.id = a.job_id \
 WHERE a.student_id = $1 \
 ORDER BY iv.scheduled_at DESC NULLS LAST, iv.round DESC LIMIT $2";

const MY_OFFER_LIST_SQL: &str = "SELECT o.id, o.application_id, j.title, j.company, j.company_logo, \
    '' AS student_name, o.position, o.salary, o.status, o.expires_at, o.responded_at, o.created_at \
 FROM offers o \
 JOIN applications a ON a.id = o.application_id \
 JOIN jobs j ON j.id = a.job_id \
 WHERE a.student_id = $1 \
 ORDER BY o.created_at DESC LIMIT $2";

#[async_trait::async_trait]
impl JobFlowRepo for SqlxJobFlowRepo {
    async fn list_applications(
        &self,
        job_id: Option<Uuid>,
        status: Option<String>,
        keyword: Option<String>,
        publisher_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> RepoResult<(Vec<ApplicationRecord>, i64)> {
        let pool = pool_or_unavailable(&self.pool)?;

        let total: i64 = sqlx::query_scalar(APP_COUNT_SQL)
            .bind(job_id)
            .bind(status.as_deref())
            .bind(keyword.as_deref())
            .bind(publisher_id)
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
            .bind(publisher_id)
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
        publisher_id: Option<Uuid>,
        remark: Option<&str>,
    ) -> RepoResult<Option<(Uuid, String, String)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let current: Option<(String, Uuid, String)> = sqlx::query_as(
            "SELECT a.status, a.student_id, j.title \
             FROM applications a JOIN jobs j ON j.id = a.job_id \
             WHERE a.id = $1 AND ($2::uuid IS NULL OR j.publisher_id = $2) \
             FOR UPDATE",
        )
        .bind(id)
        .bind(publisher_id)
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

        // 业务闭环补齐：推进到「面试中」且该投递尚无面试记录时，自动生成一条
        // 待确认面试（一周后、线上），学生端「面试与 Offer」才能确认参加；
        // 推进到「已发 Offer」且尚无 Offer 记录时自动生成待响应 Offer（14 天有效）。
        // 注：offers.application_id 为 UNIQUE，每投递仅一条 Offer 行，
        // 过期/被拒后不重复发；若已有记录则在下面按状态对齐时复用。
        if status == "interview" {
            sqlx::query(
                "INSERT INTO interviews (application_id, round, scheduled_at, mode, status) \
                 SELECT $1, COALESCE(MAX(i.round), 0) + 1, now() + interval '7 days', 'online', 'scheduled' \
                 FROM interviews i WHERE i.application_id = $1 \
                 HAVING NOT EXISTS (SELECT 1 FROM interviews WHERE application_id = $1)",
            )
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        } else if status == "offer" {
            sqlx::query(
                "INSERT INTO offers (application_id, position, salary, expires_at, status) \
                 SELECT $1, $2, NULL, now() + interval '14 days', 'issued' \
                 WHERE NOT EXISTS (SELECT 1 FROM offers WHERE application_id = $1)",
            )
            .bind(id)
            .bind(&job_title)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
            // UNIQUE 约束下每投递仅一行 Offer：此前被作废/拒绝的旧行在重新推进到
            // offer 时复活为 issued 并顺延有效期，保证学生端始终可答复。
            sqlx::query(
                "UPDATE offers SET status = 'issued', responded_at = NULL, \
                    expires_at = now() + interval '14 days', updated_at = now() \
                 WHERE application_id = $1 AND status IN ('expired', 'rejected')",
            )
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        // 子记录随状态对齐（D-01）：状态回退/终态裁决后，作废在途（issued）
        // 与已接受（accepted）的 Offer，否则残留 Offer 被学生接受会把已拒绝的
        // 投递改回已录用；直接裁决为 accepted 时在途 Offer 同步置 accepted。
        if status == "accepted" {
            sqlx::query(
                "UPDATE offers SET status = 'accepted', responded_at = now() \
                 WHERE application_id = $1 AND status = 'issued'",
            )
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        } else if status != "offer" {
            sqlx::query(
                "UPDATE offers SET status = 'expired', updated_at = now() \
                 WHERE application_id = $1 AND status IN ('issued', 'accepted')",
            )
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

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

    async fn list_offers(
        &self,
        publisher_id: Option<Uuid>,
        limit: i64,
    ) -> RepoResult<Vec<OfferRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(
            Uuid,
            Uuid,
            String,
            String,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
            String,
            Option<DateTime<Utc>>,
            Option<DateTime<Utc>>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT o.id, o.application_id, j.title, j.company, j.company_logo, \
                    COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
                    o.position, o.salary, o.status, o.expires_at, o.responded_at, o.created_at \
             FROM offers o \
             JOIN applications a ON a.id = o.application_id \
             JOIN jobs j ON j.id = a.job_id \
             JOIN users u ON u.id = a.student_id \
             WHERE ($2::uuid IS NULL OR j.publisher_id = $2) \
             ORDER BY o.created_at DESC LIMIT $1",
        )
        .bind(limit)
        .bind(publisher_id)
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
                    company_logo,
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
                        company_logo,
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

    async fn list_interviews(
        &self,
        publisher_id: Option<Uuid>,
        limit: i64,
    ) -> RepoResult<Vec<InterviewRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(
            Uuid,
            Uuid,
            String,
            String,
            Option<String>,
            String,
            i32,
            Option<DateTime<Utc>>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            Option<DateTime<Utc>>,
        )> = sqlx::query_as(
            "SELECT iv.id, iv.application_id, j.title, j.company, j.company_logo, \
                    COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
                    iv.round, iv.scheduled_at, iv.mode, iv.location, iv.meeting_url, iv.status, \
                    iv.reschedule_note, iv.reschedule_requested_at \
             FROM interviews iv \
             JOIN applications a ON a.id = iv.application_id \
             JOIN jobs j ON j.id = a.job_id \
             JOIN users u ON u.id = a.student_id \
             WHERE ($2::uuid IS NULL OR j.publisher_id = $2) \
             ORDER BY iv.scheduled_at DESC NULLS LAST, iv.round DESC LIMIT $1",
        )
        .bind(limit)
        .bind(publisher_id)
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
                    company_logo,
                    student_name,
                    round,
                    scheduled_at,
                    mode,
                    location,
                    meeting_url,
                    status,
                    reschedule_note,
                    reschedule_requested_at,
                )| {
                    InterviewRecord {
                        id,
                        application_id,
                        job_title,
                        company,
                        company_logo,
                        student_name,
                        round,
                        scheduled_at,
                        mode,
                        location,
                        meeting_url,
                        status,
                        reschedule_note,
                        reschedule_requested_at,
                    }
                },
            )
            .collect())
    }

    async fn flow_summary(&self, publisher_id: Option<Uuid>) -> RepoResult<FlowSummary> {
        let pool = pool_or_unavailable(&self.pool)?;
        let (submitted, screening, interview, offer, accepted, rejected, withdrawn): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE a.status = 'submitted'), \
                    COUNT(*) FILTER (WHERE a.status = 'screening'), \
                    COUNT(*) FILTER (WHERE a.status = 'interview'), \
                    COUNT(*) FILTER (WHERE a.status = 'offer'), \
                    COUNT(*) FILTER (WHERE a.status = 'accepted'), \
                    COUNT(*) FILTER (WHERE a.status = 'rejected'), \
                    COUNT(*) FILTER (WHERE a.status = 'withdrawn') \
             FROM applications a JOIN jobs j ON j.id = a.job_id \
             WHERE ($1::uuid IS NULL OR j.publisher_id = $1)",
        )
        .bind(publisher_id)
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
            withdrawn,
        })
    }

    async fn create_application(
        &self,
        student_id: Uuid,
        input: &NewApplication,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 只允许投递已发布职位（顺带取技能要求，用于匹配快照）
        let job: Option<(String, Vec<String>)> =
            sqlx::query_as("SELECT status, skills FROM jobs WHERE id = $1 FOR UPDATE")
                .bind(input.job_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        let Some((status, job_skills)) = job else {
            return Err(RepoError::NotFound);
        };
        if status != "published" {
            return Err(RepoError::NotFound);
        }

        // 匹配快照：与 AI 岗位推荐 / 种子共用 domain::matching 打分口径
        let skill_names: Vec<String> = sqlx::query_scalar(
            "SELECT COALESCE(array_agg(t.name ORDER BY t.sort), '{}') \
             FROM tags t \
             WHERE t.kind = 'skill' \
               AND t.slug = ANY(COALESCE((SELECT skill_tags FROM student_profiles \
                                          WHERE user_id = $1), '{}'))",
        )
        .bind(student_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let snapshot = match_snapshot(&skill_names, &job_skills);

        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO applications (job_id, student_id, resume_id, status, cover_letter, match_snapshot) \
             VALUES ($1, $2, $3, 'submitted', $4, $5) \
             RETURNING id",
        )
        .bind(input.job_id)
        .bind(student_id)
        .bind(input.resume_id)
        .bind(input.cover_letter.as_deref())
        .bind(sqlx::types::Json(snapshot))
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

    async fn list_applications_by_student(
        &self,
        student_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<ApplicationRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<AppRow> = sqlx::query_as(
            "SELECT a.id, a.job_id, j.title, j.company, j.company_logo, \
                    a.student_id, '' AS student_name, NULL::text AS student_no, NULL::text AS major, \
                    NULL::text AS resume_title, a.status, a.cover_letter, \
                    (SELECT ev.payload ->> 'remark' FROM application_events ev \
                      WHERE ev.application_id = a.id ORDER BY ev.created_at DESC LIMIT 1) AS last_remark, \
                    a.created_at, a.updated_at \
             FROM applications a \
             JOIN jobs j ON j.id = a.job_id \
             WHERE a.student_id = $1 \
             ORDER BY a.updated_at DESC LIMIT $2",
        )
        .bind(student_id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(app_row_to_record).collect())
    }

    async fn list_interviews_by_student(
        &self,
        student_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<InterviewRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(
            Uuid,
            Uuid,
            String,
            String,
            Option<String>,
            String,
            i32,
            Option<DateTime<Utc>>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            Option<DateTime<Utc>>,
        )> = sqlx::query_as(MY_INTERVIEW_LIST_SQL)
            .bind(student_id)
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
                    company_logo,
                    student_name,
                    round,
                    scheduled_at,
                    mode,
                    location,
                    meeting_url,
                    status,
                    reschedule_note,
                    reschedule_requested_at,
                )| {
                    InterviewRecord {
                        id,
                        application_id,
                        job_title,
                        company,
                        company_logo,
                        student_name,
                        round,
                        scheduled_at,
                        mode,
                        location,
                        meeting_url,
                        status,
                        reschedule_note,
                        reschedule_requested_at,
                    }
                },
            )
            .collect())
    }

    async fn list_offers_by_student(
        &self,
        student_id: Uuid,
        limit: i64,
    ) -> RepoResult<Vec<OfferRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(
            Uuid,
            Uuid,
            String,
            String,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
            String,
            Option<DateTime<Utc>>,
            Option<DateTime<Utc>>,
            DateTime<Utc>,
        )> = sqlx::query_as(MY_OFFER_LIST_SQL)
            .bind(student_id)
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
                    company_logo,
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
                        company_logo,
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

    async fn confirm_interview(&self, id: Uuid, student_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE interviews iv SET status = 'confirmed' \
             FROM applications a \
             WHERE iv.id = $1 AND iv.application_id = a.id AND a.student_id = $2 \
               AND iv.status = 'scheduled'",
        )
        .bind(id)
        .bind(student_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn withdraw_application(&self, id: Uuid, student_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 仅「已投递 / 初筛中」允许学生单方撤回；进入面试后企业已投入排期，
        // 必须走线下沟通（教师端推进为已拒绝 / 已结束），避免单方毁约。
        let old_status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM applications \
             WHERE id = $1 AND student_id = $2 AND status IN ('submitted', 'screening') \
             FOR UPDATE",
        )
        .bind(id)
        .bind(student_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let Some(old_status) = old_status else {
            tx.rollback().await.map_err(map_db_error)?;
            return Ok(false);
        };

        sqlx::query(
            "UPDATE applications SET status = 'withdrawn', updated_at = now() WHERE id = $1",
        )
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        // 事件留存：教师端投递列表的「最近备注」直接显示这句
        sqlx::query(
            "INSERT INTO application_events (application_id, from_status, to_status, operator_id, payload) \
             VALUES ($1, $2, 'withdrawn', $3, $4)",
        )
        .bind(id)
        .bind(&old_status)
        .bind(student_id)
        .bind(serde_json::json!({ "remark": "学生主动撤回投递" }))
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(true)
    }

    async fn request_interview_reschedule(
        &self,
        id: Uuid,
        student_id: Uuid,
        note: &str,
    ) -> RepoResult<Option<(String, String)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 只允许对「待确认 / 已确认」的面试提交；重复提交覆盖上一次原因。
        sqlx::query_as(
            "UPDATE interviews iv SET reschedule_note = $3, reschedule_requested_at = now(), \
                    reschedule_reason = $3, reschedule_count = reschedule_count + 1 \
             FROM applications a JOIN jobs j ON j.id = a.job_id \
             WHERE iv.id = $1 AND iv.application_id = a.id AND a.student_id = $2 \
               AND iv.status IN ('scheduled', 'confirmed') \
             RETURNING j.company, j.title",
        )
        .bind(id)
        .bind(student_id)
        .bind(note)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
    }

    async fn resolve_interview_reschedule(
        &self,
        id: Uuid,
        publisher_id: Option<Uuid>,
        action: &str,
        scheduled_at: Option<DateTime<Utc>>,
        note: Option<&str>,
    ) -> RepoResult<Option<(Uuid, String, String, Option<DateTime<Utc>>)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 锁住面试行，同时校验归属：教师只能处理本人发布职位的面试。
        let row: Option<(Uuid, Uuid, String, String, Option<DateTime<Utc>>, String)> =
            sqlx::query_as(
                "SELECT iv.application_id, a.student_id, j.company, j.title, iv.scheduled_at, a.status \
                 FROM interviews iv \
                 JOIN applications a ON a.id = iv.application_id \
                 JOIN jobs j ON j.id = a.job_id \
                 WHERE iv.id = $1 AND ($2::uuid IS NULL OR j.publisher_id = $2) \
                 FOR UPDATE OF iv",
            )
            .bind(id)
            .bind(publisher_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        let Some((application_id, student_id, company, job_title, current_at, app_status)) = row
        else {
            tx.rollback().await.map_err(map_db_error)?;
            return Ok(None);
        };

        // 改期：用教师指定的新时间（缺省保留原时间）；驳回：维持原时间。
        let new_at = if action == "reschedule" {
            scheduled_at.or(current_at)
        } else {
            current_at
        };

        sqlx::query(
            "UPDATE interviews SET scheduled_at = $2, \
                    status = CASE WHEN status = 'reschedule_requested' THEN 'scheduled' ELSE status END, \
                    reschedule_note = NULL, reschedule_requested_at = NULL, reschedule_reason = NULL \
             WHERE id = $1",
        )
        .bind(id)
        .bind(new_at)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        // 处理结果留痕：学生端 / 教师端投递列表的「最近备注」直接可读
        let remark = match action {
            "reschedule" => match new_at {
                Some(t) => format!("老师已将面试调整至 {}", t.format("%Y-%m-%d %H:%M")),
                None => "老师已处理改期申请".to_string(),
            },
            _ => "老师已确认维持原面试时间".to_string(),
        };
        let mut payload = serde_json::json!({ "remark": remark, "action": action });
        if let Some(n) = note {
            payload["reply"] = serde_json::Value::String(n.to_string());
        }
        sqlx::query(
            "INSERT INTO application_events (application_id, from_status, to_status, operator_id, payload) \
             VALUES ($1, $2, $2, NULL, $3)",
        )
        .bind(application_id)
        .bind(&app_status)
        .bind(payload)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(Some((student_id, company, job_title, new_at)))
    }

    async fn respond_offer(&self, id: Uuid, student_id: Uuid, accept: bool) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;
        // 双重校验（D-01）：Offer 须在途（issued）且投递主表仍在 offer 阶段——
        // 状态回退后残留的 Offer 不可再被答复，防止把已拒绝投递改回已录用。
        let result = sqlx::query(
            "UPDATE offers o SET status = $3, responded_at = now() \
             FROM applications a \
             WHERE o.id = $1 AND o.application_id = a.id AND a.student_id = $2 \
               AND o.status = 'issued' AND a.status = 'offer'",
        )
        .bind(id)
        .bind(student_id)
        .bind(if accept { "accepted" } else { "rejected" })
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        // 接受 Offer 即签约：投递状态同步为 accepted，保证「投递进度」「已接受」
        // 等统计口径与学生操作一致（拒绝时投递保持 offer 状态，由管理员继续跟进）。
        if accept {
            sqlx::query(
                "UPDATE applications a SET status = 'accepted', updated_at = now() \
                 FROM offers o WHERE o.id = $1 AND o.application_id = a.id",
            )
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }
        tx.commit().await.map_err(map_db_error)?;
        Ok(true)
    }
}

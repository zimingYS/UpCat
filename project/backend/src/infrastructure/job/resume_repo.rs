//! 简历仓储实现（sqlx）。
//!
//! 数据表：`resumes`（正文与状态）、`resume_reviews`（审核链）、
//! `users` + `student_profiles`（学生信息）。

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::resume::{
    FileRecord, ResumeFilter, ResumeRecord, ResumeRepo, ResumeStats, ReviewEntry, ReviewVerdict,
};

/// 简历仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxResumeRepo {
    pool: Option<PgPool>,
}

impl SqlxResumeRepo {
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

/// 列表行（含学生信息与最近一次审核）。
#[derive(sqlx::FromRow)]
struct ResumeRow {
    id: Uuid,
    student_id: Uuid,
    student_name: String,
    student_avatar_url: Option<String>,
    student_no: Option<String>,
    major: Option<String>,
    grade: Option<String>,
    class_name: Option<String>,
    gpa: Option<f64>,
    goal_direction: Option<String>,
    skill_tags: Option<Vec<String>>,
    holland_code: Option<String>,
    title: String,
    status: String,
    is_primary: bool,
    source: String,
    template: String,
    version: i32,
    content: Value,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    review_round: Option<i32>,
    review_verdict: Option<String>,
    review_comment: Option<String>,
    reviewer_name: Option<String>,
    reviewed_at: Option<DateTime<Utc>>,
}

impl From<ResumeRow> for ResumeRecord {
    fn from(row: ResumeRow) -> Self {
        ResumeRecord {
            id: row.id,
            student_id: row.student_id,
            student_name: row.student_name,
            student_avatar_url: row.student_avatar_url,
            student_no: row.student_no,
            major: row.major,
            grade: row.grade,
            class_name: row.class_name,
            gpa: row.gpa,
            goal_direction: row.goal_direction,
            skill_tags: row.skill_tags.unwrap_or_default(),
            holland_code: row.holland_code,
            title: row.title,
            status: row.status,
            is_primary: row.is_primary,
            source: row.source,
            template: row.template,
            version: row.version,
            content: row.content,
            created_at: row.created_at,
            updated_at: row.updated_at,
            review_round: row.review_round,
            review_verdict: row.review_verdict,
            review_comment: row.review_comment,
            reviewer_name: row.reviewer_name,
            reviewed_at: row.reviewed_at,
        }
    }
}

/// 列表 SQL（待审优先，其余按更新时间倒序）。
const LIST_SQL: &str = "SELECT r.id, r.student_id, \
        COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
        u.avatar_url AS student_avatar_url, \
        sp.student_no, sp.major, sp.grade, \
        sp.class_name, sp.gpa::float8 AS gpa, sp.goal_direction, sp.skill_tags, \
        hd.code AS holland_code, \
        r.title, r.status, r.is_primary, r.source, r.template, r.version, r.content, \
        r.created_at, r.updated_at, \
        rv.round AS review_round, rv.verdict AS review_verdict, \
        rv.comment AS review_comment, \
        COALESCE(NULLIF(ru.display_name, ''), ru.username) AS reviewer_name, \
        rv.created_at AS reviewed_at \
 FROM resumes r \
 JOIN users u ON u.id = r.student_id \
 LEFT JOIN student_profiles sp ON sp.user_id = r.student_id \
 LEFT JOIN LATERAL ( \
     SELECT rr.round, rr.verdict, rr.comment, rr.reviewer_id, rr.created_at \
     FROM resume_reviews rr WHERE rr.resume_id = r.id \
     ORDER BY rr.round DESC LIMIT 1 \
 ) rv ON true \
 LEFT JOIN users ru ON ru.id = rv.reviewer_id \
 LEFT JOIN LATERAL ( \
     SELECT h.code FROM holland_results h \
     WHERE h.student_id = r.student_id \
     ORDER BY h.created_at DESC LIMIT 1 \
 ) hd ON true \
 WHERE ($1::text IS NULL \
        OR u.username ILIKE '%' || $1 || '%' \
        OR u.display_name ILIKE '%' || $1 || '%' \
        OR sp.student_no ILIKE '%' || $1 || '%' \
        OR r.title ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR r.status = $2) \
 ORDER BY CASE r.status WHEN 'pending' THEN 0 ELSE 1 END, r.updated_at DESC \
 LIMIT $3 OFFSET $4";

/// 计数 SQL（与 `LIST_SQL` 的 WHERE 一致）。
const COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM resumes r \
 JOIN users u ON u.id = r.student_id \
 LEFT JOIN student_profiles sp ON sp.user_id = r.student_id \
 WHERE ($1::text IS NULL \
        OR u.username ILIKE '%' || $1 || '%' \
        OR u.display_name ILIKE '%' || $1 || '%' \
        OR sp.student_no ILIKE '%' || $1 || '%' \
        OR r.title ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR r.status = $2)";

/// 详情 SQL。
const FIND_SQL: &str = "SELECT r.id, r.student_id, \
        COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
        u.avatar_url AS student_avatar_url, \
        sp.student_no, sp.major, sp.grade, \
        sp.class_name, sp.gpa::float8 AS gpa, sp.goal_direction, sp.skill_tags, \
        hd.code AS holland_code, \
        r.title, r.status, r.is_primary, r.source, r.template, r.version, r.content, \
        r.created_at, r.updated_at, \
        rv.round AS review_round, rv.verdict AS review_verdict, \
        rv.comment AS review_comment, \
        COALESCE(NULLIF(ru.display_name, ''), ru.username) AS reviewer_name, \
        rv.created_at AS reviewed_at \
 FROM resumes r \
 JOIN users u ON u.id = r.student_id \
 LEFT JOIN student_profiles sp ON sp.user_id = r.student_id \
 LEFT JOIN LATERAL ( \
     SELECT rr.round, rr.verdict, rr.comment, rr.reviewer_id, rr.created_at \
     FROM resume_reviews rr WHERE rr.resume_id = r.id \
     ORDER BY rr.round DESC LIMIT 1 \
 ) rv ON true \
 LEFT JOIN users ru ON ru.id = rv.reviewer_id \
 LEFT JOIN LATERAL ( \
     SELECT h.code FROM holland_results h \
     WHERE h.student_id = r.student_id \
     ORDER BY h.created_at DESC LIMIT 1 \
 ) hd ON true \
 WHERE r.id = $1";

/// 学生端列表 SQL（按 student_id 过滤，更新时间倒序）。
const LIST_BY_STUDENT_SQL: &str = "SELECT r.id, r.student_id, \
        COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
        u.avatar_url AS student_avatar_url, \
        sp.student_no, sp.major, sp.grade, \
        sp.class_name, sp.gpa::float8 AS gpa, sp.goal_direction, sp.skill_tags, \
        hd.code AS holland_code, \
        r.title, r.status, r.is_primary, r.source, r.template, r.version, r.content, \
        r.created_at, r.updated_at, \
        rv.round AS review_round, rv.verdict AS review_verdict, \
        rv.comment AS review_comment, \
        COALESCE(NULLIF(ru.display_name, ''), ru.username) AS reviewer_name, \
        rv.created_at AS reviewed_at \
 FROM resumes r \
 JOIN users u ON u.id = r.student_id \
 LEFT JOIN student_profiles sp ON sp.user_id = r.student_id \
 LEFT JOIN LATERAL ( \
     SELECT rr.round, rr.verdict, rr.comment, rr.reviewer_id, rr.created_at \
     FROM resume_reviews rr WHERE rr.resume_id = r.id \
     ORDER BY rr.round DESC LIMIT 1 \
 ) rv ON true \
 LEFT JOIN users ru ON ru.id = rv.reviewer_id \
 LEFT JOIN LATERAL ( \
     SELECT h.code FROM holland_results h \
     WHERE h.student_id = r.student_id \
     ORDER BY h.created_at DESC LIMIT 1 \
 ) hd ON true \
 WHERE r.student_id = $1 \
 ORDER BY r.updated_at DESC";

/// 学生端详情 SQL（同时校验 student_id 归属，防越权）。
const FIND_OWNED_SQL: &str = "SELECT r.id, r.student_id, \
        COALESCE(NULLIF(u.display_name, ''), u.username) AS student_name, \
        u.avatar_url AS student_avatar_url, \
        sp.student_no, sp.major, sp.grade, \
        sp.class_name, sp.gpa::float8 AS gpa, sp.goal_direction, sp.skill_tags, \
        hd.code AS holland_code, \
        r.title, r.status, r.is_primary, r.source, r.template, r.version, r.content, \
        r.created_at, r.updated_at, \
        rv.round AS review_round, rv.verdict AS review_verdict, \
        rv.comment AS review_comment, \
        COALESCE(NULLIF(ru.display_name, ''), ru.username) AS reviewer_name, \
        rv.created_at AS reviewed_at \
 FROM resumes r \
 JOIN users u ON u.id = r.student_id \
 LEFT JOIN student_profiles sp ON sp.user_id = r.student_id \
 LEFT JOIN LATERAL ( \
     SELECT rr.round, rr.verdict, rr.comment, rr.reviewer_id, rr.created_at \
     FROM resume_reviews rr WHERE rr.resume_id = r.id \
     ORDER BY rr.round DESC LIMIT 1 \
 ) rv ON true \
 LEFT JOIN users ru ON ru.id = rv.reviewer_id \
 LEFT JOIN LATERAL ( \
     SELECT h.code FROM holland_results h \
     WHERE h.student_id = r.student_id \
     ORDER BY h.created_at DESC LIMIT 1 \
 ) hd ON true \
 WHERE r.id = $1 AND r.student_id = $2";

#[async_trait::async_trait]
impl ResumeRepo for SqlxResumeRepo {
    async fn store_file_meta(
        &self,
        sha256: &str,
        purpose: &str,
        original_name: &str,
        mime_type: &str,
        size_bytes: i64,
        storage_key: &str,
        uploaded_by: Uuid,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 内容寻址去重：同 sha256+purpose 复用既有行，storage_key 保持首个写入者的。
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO files (sha256, purpose, original_name, mime_type, size_bytes, storage_key, uploaded_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (sha256, purpose) DO UPDATE SET original_name = EXCLUDED.original_name \
             RETURNING id",
        )
        .bind(sha256)
        .bind(purpose)
        .bind(original_name)
        .bind(mime_type)
        .bind(size_bytes)
        .bind(storage_key)
        .bind(uploaded_by)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(id)
    }

    async fn find_resume_file(&self, resume_id: Uuid) -> RepoResult<Option<FileRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row: Option<(Uuid, String, String, i64, String)> = sqlx::query_as(
            "SELECT f.id, f.original_name, f.mime_type, f.size_bytes, f.storage_key \
             FROM resumes r JOIN files f ON f.id = r.file_id WHERE r.id = $1",
        )
        .bind(resume_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(|(id, original_name, mime_type, size_bytes, storage_key)| {
            FileRecord {
                id,
                original_name,
                mime_type,
                size_bytes,
                storage_key,
            }
        }))
    }

    async fn list(&self, filter: &ResumeFilter) -> RepoResult<Vec<ResumeRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ResumeRow>(LIST_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(i64::from(filter.page_size))
            .bind(i64::from(filter.page.saturating_sub(1)) * i64::from(filter.page_size))
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ResumeRecord::from).collect())
    }

    async fn count(&self, filter: &ResumeFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let total = sqlx::query_scalar::<_, i64>(COUNT_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(total)
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<ResumeRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ResumeRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(ResumeRecord::from))
    }

    async fn review(
        &self,
        id: Uuid,
        reviewer_id: Uuid,
        verdict: ReviewVerdict,
        comment: &str,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 行锁防止两个管理员同时审核同一份简历导致 round 冲突。
        let status: Option<String> =
            sqlx::query_scalar("SELECT status FROM resumes WHERE id = $1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        let Some(status) = status else {
            return Err(RepoError::NotFound);
        };
        if status != "pending" {
            return Err(RepoError::Conflict);
        }

        let round: i32 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(round), 0) + 1 FROM resume_reviews WHERE resume_id = $1",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query(
            "INSERT INTO resume_reviews (resume_id, reviewer_id, round, verdict, comment) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id)
        .bind(reviewer_id)
        .bind(round)
        .bind(verdict.as_str())
        .bind(comment)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query("UPDATE resumes SET status = $2, updated_at = now() WHERE id = $1")
            .bind(id)
            .bind(verdict.as_str())
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn stats(&self) -> RepoResult<ResumeStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64, i64)>(
            "SELECT COUNT(*)::bigint, \
                    COUNT(*) FILTER (WHERE status = 'pending')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'approved')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'needs_revision')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'draft')::bigint \
             FROM resumes",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(ResumeStats {
            total: row.0,
            pending: row.1,
            approved: row.2,
            needs_revision: row.3,
            draft: row.4,
        })
    }

    async fn reviews_of(&self, id: Uuid) -> RepoResult<Vec<ReviewEntry>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (i32, String, String, String, DateTime<Utc>)>(
            "SELECT rr.round, rr.verdict, rr.comment, \
                    COALESCE(NULLIF(u.display_name, ''), u.username) AS reviewer_name, \
                    rr.created_at \
             FROM resume_reviews rr JOIN users u ON u.id = rr.reviewer_id \
             WHERE rr.resume_id = $1 ORDER BY rr.round",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(round, verdict, comment, reviewer_name, created_at)| ReviewEntry {
                    round,
                    verdict,
                    comment,
                    reviewer_name,
                    created_at,
                },
            )
            .collect())
    }

    async fn list_by_student(&self, student_id: Uuid) -> RepoResult<Vec<ResumeRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ResumeRow>(LIST_BY_STUDENT_SQL)
            .bind(student_id)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ResumeRecord::from).collect())
    }

    async fn find_owned(&self, id: Uuid, student_id: Uuid) -> RepoResult<Option<ResumeRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ResumeRow>(FIND_OWNED_SQL)
            .bind(id)
            .bind(student_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(ResumeRecord::from))
    }

    async fn create_uploaded(
        &self,
        student_id: Uuid,
        title: &str,
        file_id: Option<Uuid>,
        content: Value,
    ) -> RepoResult<ResumeRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO resumes \
             (student_id, title, is_primary, status, source, template, content, version, file_id) \
             VALUES ($1, $2, false, 'draft', 'upload', 'zh-default', $3, 1, $4) \
             RETURNING id",
        )
        .bind(student_id)
        .bind(title)
        .bind(&content)
        .bind(file_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let row = sqlx::query_as::<_, ResumeRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        row.map(ResumeRecord::from)
            .ok_or_else(|| RepoError::Database("创建简历后查询失败".to_string()))
    }

    async fn create_online(
        &self,
        student_id: Uuid,
        title: &str,
        content: Value,
    ) -> RepoResult<ResumeRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO resumes \
             (student_id, title, is_primary, status, source, template, content, version) \
             VALUES ($1, $2, false, 'draft', 'online', 'zh-default', $3, 1) \
             RETURNING id",
        )
        .bind(student_id)
        .bind(title)
        .bind(&content)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let row = sqlx::query_as::<_, ResumeRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        row.map(ResumeRecord::from)
            .ok_or_else(|| RepoError::Database("创建简历后查询失败".to_string()))
    }

    async fn update_content(
        &self,
        id: Uuid,
        student_id: Uuid,
        title: &str,
        content: Value,
    ) -> RepoResult<ResumeRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let updated_id: Option<Uuid> = sqlx::query_scalar(
            // 正文变了，原有审核结论即失效：pending/approved 统一回到 draft，
            // 避免「老师已通过的版本」与「学生改过的内容」不一致。
            "UPDATE resumes SET title = $3, content = $4, \
             status = CASE WHEN status IN ('pending', 'approved') THEN 'draft' ELSE status END, \
             updated_at = now() \
             WHERE id = $1 AND student_id = $2 RETURNING id",
        )
        .bind(id)
        .bind(student_id)
        .bind(title)
        .bind(&content)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        let Some(updated_id) = updated_id else {
            return Err(RepoError::NotFound);
        };
        let row = sqlx::query_as::<_, ResumeRow>(FIND_SQL)
            .bind(updated_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        row.map(ResumeRecord::from)
            .ok_or_else(|| RepoError::Database("更新简历后查询失败".to_string()))
    }

    async fn set_primary(&self, id: Uuid, student_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 先锁住目标行，确认归属，避免对不存在的简历静默成功。
        let target: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM resumes WHERE id = $1 AND student_id = $2 FOR UPDATE",
        )
        .bind(id)
        .bind(student_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if target.is_none() {
            return Err(RepoError::NotFound);
        }

        // 必须分两步：部分唯一索引 uq_resumes_primary 在同一语句里同时改两行时
        // 会因行更新顺序出现瞬时冲突（表现为「设为默认失败」）。
        sqlx::query(
            "UPDATE resumes SET is_primary = false, updated_at = now() \
             WHERE student_id = $1 AND is_primary = true",
        )
        .bind(student_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query("UPDATE resumes SET is_primary = true, updated_at = now() WHERE id = $1 AND student_id = $2")
            .bind(id)
            .bind(student_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn delete_owned(&self, id: Uuid, student_id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let affected = sqlx::query("DELETE FROM resumes WHERE id = $1 AND student_id = $2")
            .bind(id)
            .bind(student_id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if affected.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn submit(&self, id: Uuid, student_id: Uuid) -> RepoResult<ResumeRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let updated_id: Option<Uuid> = sqlx::query_scalar(
            "UPDATE resumes SET status = 'pending', updated_at = now() \
             WHERE id = $1 AND student_id = $2 AND status = 'draft' RETURNING id",
        )
        .bind(id)
        .bind(student_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        let Some(updated_id) = updated_id else {
            return Err(RepoError::Conflict);
        };
        let row = sqlx::query_as::<_, ResumeRow>(FIND_SQL)
            .bind(updated_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        row.map(ResumeRecord::from)
            .ok_or_else(|| RepoError::Database("提交简历后查询失败".to_string()))
    }
}

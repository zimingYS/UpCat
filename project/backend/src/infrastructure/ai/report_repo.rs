//! AI 分析报告仓储实现（sqlx）。
//!
//! 数据表：`reports`（报告正文与指标快照）、`tasks`（生成任务，可选关联）。

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::report::{
    CohortStats, ReportDraft, ReportFilter, ReportRecord, ReportRepo, ReportStats, ScopeOption,
    ScopeOptions,
};

/// 报告仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxReportRepo {
    pool: Option<PgPool>,
}

impl SqlxReportRepo {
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
struct ReportRow {
    id: Uuid,
    title: String,
    kind: String,
    scope: String,
    scope_value: Option<String>,
    status: String,
    engine: String,
    summary: String,
    content: String,
    metrics: Value,
    error: Option<String>,
    generated_by: Option<Uuid>,
    generated_by_name: Option<String>,
    created_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
}

impl From<ReportRow> for ReportRecord {
    fn from(row: ReportRow) -> Self {
        ReportRecord {
            id: row.id,
            title: row.title,
            kind: row.kind,
            scope: row.scope,
            scope_value: row.scope_value,
            status: row.status,
            engine: row.engine,
            summary: row.summary,
            content: row.content,
            metrics: row.metrics,
            error: row.error,
            generated_by: row.generated_by,
            generated_by_name: row.generated_by_name,
            created_at: row.created_at,
            finished_at: row.finished_at,
        }
    }
}

/// 列表 SQL（静态字符串，sqlx 不接受运行时拼接）。
/// `$6` 限定生成者：教师端只看自己生成的报告。
const LIST_SQL: &str = "SELECT r.id, r.title, r.kind, r.scope, r.scope_value, r.status, r.engine, \
        r.summary, r.content, r.metrics, r.error, r.generated_by, \
        COALESCE(NULLIF(g.display_name, ''), g.username) AS generated_by_name, \
        r.created_at, r.finished_at FROM reports r \
 LEFT JOIN users g ON g.id = r.generated_by \
 WHERE ($1::text IS NULL OR r.title ILIKE '%' || $1 || '%' OR r.summary ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR r.status = $2) \
   AND ($3::text IS NULL OR r.kind = $3) \
   AND ($6::uuid IS NULL OR r.generated_by = $6) \
 ORDER BY r.created_at DESC LIMIT $4 OFFSET $5";

/// 计数 SQL（与 `LIST_SQL` 的 WHERE 一致）。
const COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM reports \
 WHERE ($1::text IS NULL OR title ILIKE '%' || $1 || '%' OR summary ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR status = $2) \
   AND ($3::text IS NULL OR kind = $3) \
   AND ($4::uuid IS NULL OR generated_by = $4)";

/// 详情 SQL。
const FIND_SQL: &str = "SELECT r.id, r.title, r.kind, r.scope, r.scope_value, r.status, r.engine, \
        r.summary, r.content, r.metrics, r.error, r.generated_by, \
        COALESCE(NULLIF(g.display_name, ''), g.username) AS generated_by_name, \
        r.created_at, r.finished_at FROM reports r \
 LEFT JOIN users g ON g.id = r.generated_by WHERE r.id = $1";

/// 口径内学生群像聚合。
/// 先用统计范围圈定学生集合，再分别聚合去向登记与投递数据；只产出聚合数字。
const COHORT_SQL: &str = "WITH scope_students AS ( \
    SELECT u.id FROM users u \
    LEFT JOIN student_profiles sp ON sp.user_id = u.id \
    WHERE u.role = 'student' \
      AND ($3::uuid IS NULL OR u.advisor_id = $3) \
      AND ( \
        $1::text = 'platform' \
        OR ($1::text = 'grade' AND sp.grade = $2) \
        OR ($1::text = 'class' AND sp.class_name = $2) \
        OR ($1::text = 'major' AND sp.major = $2) \
      ) \
) \
SELECT \
    (SELECT COUNT(*) FROM scope_students)::bigint AS students, \
    (SELECT COUNT(*) FROM career_outcomes co JOIN scope_students s ON s.id = co.student_id \
       WHERE co.status = 'confirmed')::bigint AS destinations, \
    (SELECT COUNT(*) FROM career_outcomes co JOIN scope_students s ON s.id = co.student_id \
       WHERE co.status = 'confirmed' AND co.kind = 'employment')::bigint AS employment, \
    (SELECT COUNT(*) FROM career_outcomes co JOIN scope_students s ON s.id = co.student_id \
       WHERE co.status = 'confirmed' AND co.kind = 'further_study')::bigint AS further_study, \
    (SELECT COUNT(*) FROM applications a JOIN scope_students s ON s.id = a.student_id \
       WHERE a.status <> 'withdrawn')::bigint AS applications, \
    (SELECT COUNT(*) FROM applications a JOIN scope_students s ON s.id = a.student_id \
       WHERE a.status IN ('offer', 'accepted'))::bigint AS offers";

/// 口径内可选值：年级 / 班级 / 专业各按值分组计数（一次查完）。
const SCOPE_OPTIONS_SQL: &str = "WITH scope_students AS ( \
    SELECT sp.grade, sp.class_name, sp.major FROM users u \
    LEFT JOIN student_profiles sp ON sp.user_id = u.id \
    WHERE u.role = 'student' AND ($1::uuid IS NULL OR u.advisor_id = $1) \
) \
SELECT 'grade' AS kind, grade AS value, COUNT(*)::bigint AS students \
  FROM scope_students WHERE grade IS NOT NULL AND btrim(grade) <> '' GROUP BY grade \
UNION ALL \
SELECT 'class', class_name, COUNT(*)::bigint \
  FROM scope_students WHERE class_name IS NOT NULL AND btrim(class_name) <> '' GROUP BY class_name \
UNION ALL \
SELECT 'major', major, COUNT(*)::bigint \
  FROM scope_students WHERE major IS NOT NULL AND btrim(major) <> '' GROUP BY major \
ORDER BY kind, students DESC, value";

#[async_trait::async_trait]
impl ReportRepo for SqlxReportRepo {
    async fn list(&self, filter: &ReportFilter) -> RepoResult<Vec<ReportRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ReportRow>(LIST_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(filter.kind.as_deref())
            .bind(i64::from(filter.page_size))
            .bind(i64::from(filter.page.saturating_sub(1)) * i64::from(filter.page_size))
            .bind(filter.generated_by)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ReportRecord::from).collect())
    }

    async fn count(&self, filter: &ReportFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let total = sqlx::query_scalar::<_, i64>(COUNT_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(filter.kind.as_deref())
            .bind(filter.generated_by)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(total)
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<ReportRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ReportRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(ReportRecord::from))
    }

    async fn create(
        &self,
        draft: &ReportDraft,
        generated_by: Uuid,
        task_id: Option<Uuid>,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id = sqlx::query_scalar(
            "INSERT INTO reports (title, kind, scope, scope_value, status, task_id, generated_by) \
             VALUES ($1, $2, $3, $4, 'running', $5, $6) RETURNING id",
        )
        .bind(&draft.title)
        .bind(&draft.kind)
        .bind(&draft.scope)
        .bind(draft.scope_value.as_deref())
        .bind(task_id)
        .bind(generated_by)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(id)
    }

    async fn finish(
        &self,
        id: Uuid,
        engine: &str,
        summary: &str,
        content: &str,
        metrics: &Value,
    ) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE reports SET status = 'done', engine = $2, summary = $3, content = $4, \
                    metrics = $5, error = NULL, finished_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(engine)
        .bind(summary)
        .bind(content)
        .bind(metrics)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn fail(&self, id: Uuid, error: &str) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE reports SET status = 'failed', error = $2, finished_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(error)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM reports WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn stats(&self, generated_by: Option<Uuid>) -> RepoResult<ReportStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64)>(
            "SELECT COUNT(*)::bigint, \
                    COUNT(*) FILTER (WHERE status = 'done')::bigint, \
                    COUNT(*) FILTER (WHERE status IN ('pending', 'running'))::bigint, \
                    COUNT(*) FILTER (WHERE status = 'failed')::bigint \
             FROM reports \
             WHERE ($1::uuid IS NULL OR generated_by = $1)",
        )
        .bind(generated_by)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(ReportStats {
            total: row.0,
            done: row.1,
            running: row.2,
            failed: row.3,
        })
    }

    async fn cohort(
        &self,
        scope: &str,
        scope_value: Option<&str>,
        advisor: Option<Uuid>,
    ) -> RepoResult<CohortStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64, i64, i64)>(COHORT_SQL)
            .bind(scope)
            .bind(scope_value)
            .bind(advisor)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(CohortStats {
            students: row.0,
            destinations: row.1,
            employment: row.2,
            further_study: row.3,
            applications: row.4,
            offers: row.5,
        })
    }

    async fn scope_options(&self, advisor: Option<Uuid>) -> RepoResult<ScopeOptions> {
        let pool = pool_or_unavailable(&self.pool)?;

        // 三个维度一次查完：kind 区分年级 / 班级 / 专业，value 为去重后的值。
        let rows = sqlx::query_as::<_, (String, String, i64)>(SCOPE_OPTIONS_SQL)
            .bind(advisor)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;

        // 全量基数：用于「不筛选时覆盖多少学生」的提示。
        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*)::bigint FROM users u \
             WHERE u.role = 'student' AND ($1::uuid IS NULL OR u.advisor_id = $1)",
        )
        .bind(advisor)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let advisors = if advisor.is_none() {
            let rows = sqlx::query_as::<_, (Uuid, String, i64)>(
                "SELECT t.id, COALESCE(t.display_name, t.username), COUNT(s.id)::bigint \
                 FROM users t LEFT JOIN users s ON s.advisor_id = t.id AND s.role = 'student' \
                 WHERE t.role = 'teacher' \
                 GROUP BY t.id, t.display_name, t.username \
                 ORDER BY COUNT(s.id) DESC, COALESCE(t.display_name, t.username)",
            )
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
            rows.into_iter()
                .map(|(id, name, students)| ScopeOption {
                    value: id.to_string(),
                    label: name,
                    students,
                })
                .collect()
        } else {
            Vec::new()
        };

        let mut options = ScopeOptions {
            total_students: total,
            advisors,
            ..Default::default()
        };
        for (kind, value, students) in rows {
            let item = ScopeOption {
                label: value.clone(),
                value,
                students,
            };
            match kind.as_str() {
                "grade" => options.grades.push(item),
                "class" => options.classes.push(item),
                "major" => options.majors.push(item),
                _ => {}
            }
        }
        Ok(options)
    }
}

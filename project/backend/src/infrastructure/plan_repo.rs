//! SQLx 规划仓储：`study_targets` / `study_plans` / `plan_checkins`。
//!
//! 目标列表的 `locked` 标记通过 LEFT JOIN `career_outcomes`（同院校）计算，
//! 避免「升学目标 0/4 已锁定」一类统计再发一条查询。

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::plan::{NewTarget, PlanCheckin, PlanRepo, StudyPlan, StudyTarget};
use crate::domain::ports::{RepoError, RepoResult};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => {
            if matches!(&other, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
            {
                return RepoError::Conflict;
            }
            RepoError::Database(other.to_string())
        }
    }
}

const TARGET_SQL: &str = "SELECT t.id, t.kind, t.institution_id, i.name, t.major_id, m.name, \
     t.status, t.note, t.created_at, \
     EXISTS(SELECT 1 FROM career_outcomes co \
            WHERE co.student_id = t.student_id \
              AND co.institution_id IS NOT NULL \
              AND co.institution_id = t.institution_id) AS locked \
     FROM study_targets t \
     LEFT JOIN institutions i ON i.id = t.institution_id \
     LEFT JOIN majors m ON m.id = t.major_id \
     WHERE t.student_id = $1 AND t.kind <> 'favorite' \
     ORDER BY t.created_at DESC";

/// 按主键取单条目标（ belonging 校验在 WHERE 内完成）。
const TARGET_BY_ID_SQL: &str = "SELECT t.id, t.kind, t.institution_id, i.name, t.major_id, m.name, \
     t.status, t.note, t.created_at, \
     EXISTS(SELECT 1 FROM career_outcomes co \
            WHERE co.student_id = t.student_id \
              AND co.institution_id IS NOT NULL \
              AND co.institution_id = t.institution_id) AS locked \
     FROM study_targets t \
     LEFT JOIN institutions i ON i.id = t.institution_id \
     LEFT JOIN majors m ON m.id = t.major_id \
     WHERE t.student_id = $1 AND t.id = $2";

#[derive(Clone)]
pub struct SqlxPlanRepo {
    pool: Option<PgPool>,
}

impl SqlxPlanRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }

    fn pool(&self) -> RepoResult<&PgPool> {
        pool_or_unavailable(&self.pool)
    }
}

type TargetRow = (
    Uuid,
    String,
    Option<Uuid>,
    Option<String>,
    Option<Uuid>,
    Option<String>,
    String,
    Option<String>,
    chrono::DateTime<chrono::Utc>,
    bool,
);

fn map_target(row: TargetRow) -> StudyTarget {
    StudyTarget {
        id: row.0,
        kind: row.1,
        institution_id: row.2,
        institution_name: row.3,
        major_id: row.4,
        major_name: row.5,
        status: row.6,
        note: row.7,
        locked: row.9,
        created_at: row.8,
    }
}

type PlanRow = (
    Uuid,
    i32,
    bool,
    String,
    serde_json::Value,
    String,
    String,
    chrono::DateTime<chrono::Utc>,
    Option<Uuid>,
);

fn map_plan(row: PlanRow) -> StudyPlan {
    StudyPlan {
        id: row.0,
        version: row.1,
        is_current: row.2,
        target_id: row.8,
        title: row.3,
        content: row.4,
        generated_by: row.5,
        status: row.6,
        created_at: row.7,
    }
}

#[async_trait]
impl PlanRepo for SqlxPlanRepo {
    async fn baseline(&self, student_id: Uuid) -> RepoResult<(Option<i32>, Option<i32>)> {
        let pool = self.pool()?;
        let row = sqlx::query_as::<_, (Option<i32>, Option<i32>)>(
            "SELECT baseline_score, baseline_rank FROM student_profiles WHERE user_id = $1",
        )
        .bind(student_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.unwrap_or((None, None)))
    }

    async fn set_baseline(
        &self,
        student_id: Uuid,
        score: Option<i32>,
        rank: Option<i32>,
    ) -> RepoResult<()> {
        let pool = self.pool()?;
        // 学生档案可能在注册后才补建，用 upsert 兜底（student_no 空串不参与唯一约束）。
        sqlx::query(
            "INSERT INTO student_profiles (user_id, student_no, baseline_score, baseline_rank) \
             VALUES ($1, '', $2, $3) \
             ON CONFLICT (user_id) DO UPDATE SET \
                baseline_score = EXCLUDED.baseline_score, \
                baseline_rank = EXCLUDED.baseline_rank, \
                updated_at = now()",
        )
        .bind(student_id)
        .bind(score)
        .bind(rank)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn latest_mock(&self, student_id: Uuid) -> RepoResult<Option<(NaiveDate, f64)>> {
        let pool = self.pool()?;
        let row = sqlx::query_as::<_, (NaiveDate, f64)>(
            "SELECT log_date, mock_score::float8 FROM plan_checkins \
             WHERE student_id = $1 AND mock_score IS NOT NULL \
             ORDER BY log_date DESC, created_at DESC LIMIT 1",
        )
        .bind(student_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row)
    }

    async fn score_rank_curve(&self) -> RepoResult<Vec<(i32, i32)>> {
        let pool = self.pool()?;
        // 同一分数取平均位次：招生规模不同的院校会让单个样本抖动很大，
        // 聚合后曲线才单调，插值结果不会出现「分数高反而位次低」的荒谬值。
        let rows = sqlx::query_as::<_, (i32, i32)>(
            "SELECT min_score, round(avg(min_rank))::int \
             FROM admission_records \
             WHERE min_rank IS NOT NULL AND min_score IS NOT NULL \
               AND year = (SELECT max(year) FROM admission_records WHERE min_rank IS NOT NULL) \
             GROUP BY min_score ORDER BY min_score DESC",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows)
    }

    async fn list_targets(&self, student_id: Uuid) -> RepoResult<Vec<StudyTarget>> {
        let pool = self.pool()?;
        let rows = sqlx::query_as::<_, TargetRow>(TARGET_SQL)
            .bind(student_id)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(map_target).collect())
    }

    async fn create_target(&self, student_id: Uuid, input: &NewTarget) -> RepoResult<StudyTarget> {
        let pool = self.pool()?;
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO study_targets (student_id, kind, institution_id, major_id, note) \
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(student_id)
        .bind(&input.kind)
        .bind(input.institution_id)
        .bind(input.major_id)
        .bind(input.note.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let row = sqlx::query_as::<_, TargetRow>(TARGET_BY_ID_SQL)
            .bind(student_id)
            .bind(id)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(map_target(row))
    }

    async fn update_target(
        &self,
        student_id: Uuid,
        id: Uuid,
        status: Option<&str>,
        note: Option<&str>,
    ) -> RepoResult<StudyTarget> {
        let pool = self.pool()?;
        let updated = sqlx::query(
            "UPDATE study_targets SET \
                status = COALESCE($3, status), \
                note = CASE WHEN $4::text IS NULL THEN note ELSE NULLIF($4, '') END, \
                updated_at = now() \
             WHERE id = $2 AND student_id = $1",
        )
        .bind(student_id)
        .bind(id)
        .bind(status)
        .bind(note)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if updated.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }

        let row = sqlx::query_as::<_, TargetRow>(TARGET_BY_ID_SQL)
            .bind(student_id)
            .bind(id)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(map_target(row))
    }

    async fn delete_target(&self, student_id: Uuid, id: Uuid) -> RepoResult<()> {
        let pool = self.pool()?;
        let deleted = sqlx::query("DELETE FROM study_targets WHERE id = $2 AND student_id = $1")
            .bind(student_id)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if deleted.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn current_plan(&self, student_id: Uuid) -> RepoResult<Option<StudyPlan>> {
        let pool = self.pool()?;
        let row = sqlx::query_as::<_, PlanRow>(
            "SELECT id, version, is_current, title, content, generated_by, status, created_at, target_id \
             FROM study_plans WHERE student_id = $1 AND is_current",
        )
        .bind(student_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(map_plan))
    }

    async fn save_plan(
        &self,
        student_id: Uuid,
        target_id: Option<Uuid>,
        title: &str,
        content: &serde_json::Value,
        generated_by: &str,
    ) -> RepoResult<StudyPlan> {
        let pool = self.pool()?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 版本号 = 当前最大版本 + 1；新记录成为唯一 current。
        let next_version: i32 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(version), 0) + 1 FROM study_plans WHERE student_id = $1",
        )
        .bind(student_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query("UPDATE study_plans SET is_current = false WHERE student_id = $1")
            .bind(student_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        let row = sqlx::query_as::<_, PlanRow>(
            "INSERT INTO study_plans (student_id, target_id, version, is_current, title, content, generated_by) \
             VALUES ($1, $2, $3, true, $4, $5, $6) \
             RETURNING id, version, is_current, title, content, generated_by, status, created_at, target_id",
        )
        .bind(student_id)
        .bind(target_id)
        .bind(next_version)
        .bind(title)
        .bind(content.clone())
        .bind(generated_by)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(map_plan(row))
    }

    async fn ensure_current_plan(&self, student_id: Uuid) -> RepoResult<StudyPlan> {
        if let Some(plan) = self.current_plan(student_id).await? {
            return Ok(plan);
        }
        self.save_plan(
            student_id,
            None,
            "备考计划",
            &serde_json::json!({ "phases": [], "advice": [] }),
            "manual",
        )
        .await
    }

    async fn upsert_checkin(
        &self,
        student_id: Uuid,
        plan_id: Uuid,
        log_date: NaiveDate,
        task_key: &str,
        minutes: i32,
        mock_score: Option<f64>,
        note: Option<&str>,
    ) -> RepoResult<PlanCheckin> {
        let pool = self.pool()?;
        let row = sqlx::query_as::<_, (Uuid, NaiveDate, String, i32, Option<f64>, Option<String>)>(
            "INSERT INTO plan_checkins (plan_id, student_id, log_date, task_key, minutes, mock_score, note) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (plan_id, log_date, task_key) DO UPDATE SET \
                minutes = EXCLUDED.minutes, mock_score = EXCLUDED.mock_score, \
                note = EXCLUDED.note, updated_at = now() \
             RETURNING id, log_date, task_key, minutes, mock_score::float8, note",
        )
        .bind(plan_id)
        .bind(student_id)
        .bind(log_date)
        .bind(task_key)
        .bind(minutes)
        .bind(mock_score)
        .bind(note)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(PlanCheckin {
            id: row.0,
            log_date: row.1,
            task_key: row.2,
            minutes: row.3,
            mock_score: row.4,
            note: row.5,
        })
    }

    async fn list_checkins(&self, student_id: Uuid, days: i32) -> RepoResult<Vec<PlanCheckin>> {
        let pool = self.pool()?;
        let rows =
            sqlx::query_as::<_, (Uuid, NaiveDate, String, i32, Option<f64>, Option<String>)>(
                "SELECT id, log_date, task_key, minutes, mock_score::float8, note \
             FROM plan_checkins \
             WHERE student_id = $1 AND log_date >= CURRENT_DATE - ($2::int - 1) \
             ORDER BY log_date DESC, created_at DESC",
            )
            .bind(student_id)
            .bind(days)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|row| PlanCheckin {
                id: row.0,
                log_date: row.1,
                task_key: row.2,
                minutes: row.3,
                mock_score: row.4,
                note: row.5,
            })
            .collect())
    }
}

//! SQLx 去向仓储：`career_outcomes`（教师确认流）。

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::destination::{
    CareerOutcome, DestinationItem, DestinationRepo, DestinationSummary,
};
use crate::domain::ports::{RepoError, RepoResult};

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

#[derive(Clone)]
pub struct SqlxDestinationRepo {
    pool: Option<PgPool>,
}

impl SqlxDestinationRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }

    fn pool(&self) -> RepoResult<&PgPool> {
        self.pool.as_ref().ok_or(RepoError::Unavailable)
    }
}

type OutcomeRow = (
    Uuid,
    Uuid,
    String,
    Option<Uuid>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    Option<chrono::DateTime<chrono::Utc>>,
    chrono::DateTime<chrono::Utc>,
);

const GET_OUTCOME_SQL: &str = "SELECT co.id, co.student_id, co.kind, co.institution_id, i.name, \
     co.company, co.position, co.status, co.reject_reason, co.confirmed_at, co.updated_at \
     FROM career_outcomes co \
     LEFT JOIN institutions i ON i.id = co.institution_id \
     WHERE co.student_id = $1";

fn map_outcome(row: OutcomeRow) -> CareerOutcome {
    CareerOutcome {
        id: row.0,
        student_id: row.1,
        kind: row.2,
        institution_id: row.3,
        institution_name: row.4,
        company: row.5,
        position: row.6,
        status: row.7,
        reject_reason: row.8,
        confirmed_at: row.9,
        updated_at: row.10,
    }
}

#[async_trait]
impl DestinationRepo for SqlxDestinationRepo {
    async fn get_outcome(&self, student_id: Uuid) -> RepoResult<Option<CareerOutcome>> {
        let pool = self.pool()?;
        let row = sqlx::query_as::<_, OutcomeRow>(GET_OUTCOME_SQL)
            .bind(student_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(map_outcome))
    }

    async fn upsert_outcome(
        &self,
        student_id: Uuid,
        kind: &str,
        institution_id: Option<Uuid>,
        company: Option<&str>,
        position: Option<&str>,
    ) -> RepoResult<CareerOutcome> {
        let pool = self.pool()?;
        sqlx::query(
            "INSERT INTO career_outcomes (student_id, kind, institution_id, company, position) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (student_id) DO UPDATE SET \
                kind = EXCLUDED.kind, institution_id = EXCLUDED.institution_id, \
                company = EXCLUDED.company, position = EXCLUDED.position, \
                status = 'pending', reject_reason = NULL, \
                confirmed_by = NULL, confirmed_at = NULL, updated_at = now()",
        )
        .bind(student_id)
        .bind(kind)
        .bind(institution_id)
        .bind(company)
        .bind(position)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        self.get_outcome(student_id)
            .await?
            .ok_or(RepoError::NotFound)
    }

    async fn list_for_teacher(&self) -> RepoResult<Vec<DestinationItem>> {
        let pool = self.pool()?;
        const LIST_SQL: &str = "SELECT co.id, co.student_id, co.kind, co.institution_id, i.name, \
             co.company, co.position, co.status, co.reject_reason, co.confirmed_at, co.updated_at, \
             u.display_name, sp.student_no \
             FROM career_outcomes co \
             LEFT JOIN institutions i ON i.id = co.institution_id \
             JOIN users u ON u.id = co.student_id \
             LEFT JOIN student_profiles sp ON sp.user_id = co.student_id \
             ORDER BY co.status = 'pending' DESC, co.updated_at DESC";
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                String,
                Option<Uuid>,
                Option<String>,
                Option<String>,
                Option<String>,
                String,
                Option<String>,
                Option<chrono::DateTime<chrono::Utc>>,
                chrono::DateTime<chrono::Utc>,
                Option<String>,
                Option<String>,
            ),
        >(LIST_SQL)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|row| DestinationItem {
                outcome: map_outcome((
                    row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9, row.10,
                )),
                student_name: row.11,
                student_no: row.12,
            })
            .collect())
    }

    async fn review(
        &self,
        student_id: Uuid,
        action: &str,
        reviewer_id: Uuid,
        reason: Option<&str>,
    ) -> RepoResult<CareerOutcome> {
        let pool = self.pool()?;
        let (status, reject_reason) = match action {
            "confirm" => ("confirmed", None),
            _ => ("rejected", reason.map(str::to_string)),
        };
        let updated = sqlx::query(
            "UPDATE career_outcomes SET status = $2, reject_reason = $3, \
                confirmed_by = $4, confirmed_at = CASE WHEN $2 = 'confirmed' THEN now() ELSE NULL END, \
                updated_at = now() \
             WHERE student_id = $1",
        )
        .bind(student_id)
        .bind(status)
        .bind(reject_reason)
        .bind(reviewer_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if updated.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        self.get_outcome(student_id)
            .await?
            .ok_or(RepoError::NotFound)
    }

    async fn summary(&self) -> RepoResult<DestinationSummary> {
        let pool = self.pool()?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64)>(
            "SELECT \
                COUNT(*) FILTER (WHERE kind = 'further_study' AND status = 'confirmed'), \
                COUNT(*) FILTER (WHERE kind = 'employment' AND status = 'confirmed'), \
                COUNT(*) FILTER (WHERE kind = 'job_hunting' AND status = 'confirmed'), \
                COUNT(*) FILTER (WHERE status = 'pending') \
             FROM career_outcomes",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(DestinationSummary {
            further_study: row.0,
            employment: row.1,
            job_hunting: row.2,
            pending: row.3,
        })
    }
}

//! 霍兰德测评仓储（sqlx 运行时 API，字面量 SQL + 参数绑定）。

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::assessment::{
    HollandRepo, HollandResult, NewHollandResult, ScaleItem,
};
use crate::domain::ports::{RepoError, RepoResult};

#[derive(Clone)]
pub struct SqlxHollandRepo {
    pool: Option<PgPool>,
}

impl SqlxHollandRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        _ => RepoError::Database(err.to_string()),
    }
}

type HollandRow = (Uuid, String, Value, Value, DateTime<Utc>, Option<Value>);

fn row_to_result(row: HollandRow) -> HollandResult {
    let (id, code, answers, scores, created_at, ai_report) = row;
    HollandResult {
        id,
        code,
        answers,
        scores,
        created_at,
        ai_report,
    }
}

// 字面量 SQL + 参数绑定：不使用 format! 拼接，避免 SQL 注入面与只读审查歧义。
const SCALE_ITEMS_SQL: &str =
    "SELECT item_key, dimension, wording, sort_order FROM holland_scale_items ORDER BY sort_order";

const LATEST_SQL: &str = "SELECT id, code, answers, scores, created_at, ai_report \
     FROM holland_results WHERE student_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1";

const INSERT_SQL: &str = "INSERT INTO holland_results (student_id, answers, scores, code) \
     VALUES ($1, $2, $3, $4) \
     RETURNING id, code, answers, scores, created_at, ai_report";

#[async_trait::async_trait]
impl HollandRepo for SqlxHollandRepo {
    async fn scale_items(&self) -> RepoResult<Vec<ScaleItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(String, String, String, i32)> = sqlx::query_as(SCALE_ITEMS_SQL)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(item_key, dimension, wording, sort_order)| ScaleItem {
                item_key,
                dimension,
                wording,
                sort_order,
            })
            .collect())
    }
    async fn latest(&self, student_id: Uuid) -> RepoResult<Option<HollandResult>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row: Option<HollandRow> = sqlx::query_as(LATEST_SQL)
            .bind(student_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(row_to_result))
    }

    async fn submit(
        &self,
        student_id: Uuid,
        input: &NewHollandResult,
    ) -> RepoResult<HollandResult> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row: HollandRow = sqlx::query_as(INSERT_SQL)
            .bind(student_id)
            .bind(&input.answers)
            .bind(&input.scores)
            .bind(&input.code)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row_to_result(row))
    }

    async fn save_ai_report(&self, id: Uuid, student_id: Uuid, report: &Value) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let affected = sqlx::query(
            "UPDATE holland_results SET ai_report = $3 WHERE id = $1 AND student_id = $2",
        )
        .bind(id)
        .bind(student_id)
        .bind(report)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if affected.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }
}

//! 首页聚合只读仓储（SQLx **运行时** API）。
//!
//! 约束：字面量 SQL + 参数绑定（禁用 `sqlx::query!`/`query_as!` 宏，禁止 `format!` 拼 SQL）；
//! **纯只读、无事务、无写路径**；`db=None` 或连接层失败统一返回 `RepoError::Unavailable`（上层映射 503）。

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult, SchoolRepo};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

#[derive(Clone)]
pub struct SqlxSchoolRepo {
    pool: Option<PgPool>,
}

impl SqlxSchoolRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SchoolRepo for SqlxSchoolRepo {
    async fn find_name(&self, school_id: Uuid) -> RepoResult<Option<String>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (String,)>("SELECT name FROM schools WHERE id = $1")
            .bind(school_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(|(name,)| name))
    }

    async fn list_all(&self) -> RepoResult<Vec<(Uuid, String)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows =
            sqlx::query_as::<_, (Uuid, String)>("SELECT id, name FROM schools ORDER BY created_at")
                .fetch_all(pool)
                .await
                .map_err(map_db_error)?;
        Ok(rows)
    }
}

// ---------------------------------------------------------------------------
// 学生看板聚合（个人看板页）：纯只读，逐表小查询组合成 StudentBoard。
// ---------------------------------------------------------------------------

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;

use crate::domain::dashboard::{
    HollandSummary, InterviewTodo, MockScore, OfferTodo, PlanSummary, StudentBoard,
};
use crate::domain::ports::BoardRepo;

#[derive(Clone)]
pub struct SqlxBoardRepo {
    pool: Option<PgPool>,
}

impl SqlxBoardRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

/// 解析 phases[].weeks（如「第1-12周」）里的最大周数，规划总时长兜底 12 周。
fn plan_total_weeks(content: &Value) -> i64 {
    let mut max_week = 0_i64;
    if let Some(phases) = content.get("phases").and_then(Value::as_array) {
        for phase in phases {
            if let Some(weeks) = phase.get("weeks").and_then(Value::as_str) {
                for part in weeks.split(['-', '~', '—', '至']) {
                    let digits: String = part.chars().filter(char::is_ascii_digit).collect();
                    if let Ok(number) = digits.parse::<i64>() {
                        max_week = max_week.max(number);
                    }
                }
            }
        }
    }
    if max_week > 0 {
        max_week
    } else {
        12
    }
}

#[async_trait]
impl BoardRepo for SqlxBoardRepo {
    async fn student_board(&self, student_id: Uuid) -> RepoResult<StudentBoard> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut board = StudentBoard::default();

        // 1) 升学目标：总数 / 备考中 / 已达成
        let (targets_total, targets_preparing, targets_done): (i64, i64, i64) = sqlx::query_as(
            "SELECT count(*), \
                    count(*) FILTER (WHERE status = 'preparing'), \
                    count(*) FILTER (WHERE status = 'submitted') \
             FROM study_targets WHERE student_id = $1",
        )
        .bind(student_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        board.targets_total = targets_total;
        board.targets_preparing = targets_preparing;
        board.targets_done = targets_done;

        // 2) 累计有效打卡天数
        let (checkin_days,): (i64,) = sqlx::query_as(
            "SELECT count(DISTINCT log_date) FROM plan_checkins WHERE student_id = $1",
        )
        .bind(student_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        board.checkin_days = checkin_days;

        // 3) 模考分数序列（最近 20 条，按日期升序返回）
        let rows: Vec<(NaiveDate, i32)> = sqlx::query_as(
            "SELECT log_date, mock_score::int FROM plan_checkins \
             WHERE student_id = $1 AND mock_score IS NOT NULL \
             ORDER BY log_date DESC LIMIT 20",
        )
        .bind(student_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        board.mock_scores = rows
            .into_iter()
            .rev()
            .map(|(log_date, score)| MockScore { log_date, score })
            .collect();

        // 4) 投递：总数与按状态计数
        let (applications_total,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM applications WHERE student_id = $1",
        )
        .bind(student_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        board.applications_total = applications_total;
        let status_rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT status, count(*) FROM applications WHERE student_id = $1 \
             GROUP BY status ORDER BY count(*) DESC",
        )
        .bind(student_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        board.apps_by_status = status_rows;

        // 5) 面试：总场次 + 近期待确认（scheduled/confirmed 且未过期）
        let (interviews_total,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM interviews i \
             JOIN applications a ON a.id = i.application_id \
             WHERE a.student_id = $1",
        )
        .bind(student_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        board.interviews_total = interviews_total;
        let interview_rows: Vec<(Uuid, i32, String, Option<DateTime<Utc>>, Option<String>, Option<String>)> =
            sqlx::query_as(
                "SELECT i.id, i.round, i.mode, i.scheduled_at, j.title, j.company \
                 FROM interviews i \
                 JOIN applications a ON a.id = i.application_id \
                 JOIN jobs j ON j.id = a.job_id \
                 WHERE a.student_id = $1 AND i.status IN ('scheduled', 'confirmed') \
                   AND i.scheduled_at IS NOT NULL \
                 ORDER BY i.scheduled_at LIMIT 5",
            )
            .bind(student_id)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        board.upcoming_interviews = interview_rows
            .into_iter()
            .map(|(id, round, mode, scheduled_at, job_title, company)| InterviewTodo {
                id,
                round,
                mode,
                scheduled_at,
                job_title,
                company,
            })
            .collect();

        // 6) Offer：总数 + 待回应(issued)明细
        let (offers_total,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM offers o \
             JOIN applications a ON a.id = o.application_id \
             WHERE a.student_id = $1",
        )
        .bind(student_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        board.offers_total = offers_total;
        let offer_rows: Vec<(Uuid, String, Option<String>, Option<DateTime<Utc>>, Option<String>)> =
            sqlx::query_as(
                "SELECT o.id, o.position, o.salary, o.expires_at, j.company \
                 FROM offers o \
                 JOIN applications a ON a.id = o.application_id \
                 JOIN jobs j ON j.id = a.job_id \
                 WHERE a.student_id = $1 AND o.status = 'issued' \
                 ORDER BY o.created_at DESC LIMIT 5",
            )
            .bind(student_id)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        board.offers_pending = offer_rows
            .into_iter()
            .map(|(id, position, salary, expires_at, company)| OfferTodo {
                id,
                position,
                salary,
                expires_at,
                company,
            })
            .collect();

        // 7) 最近一次霍兰德测评
        let holland_row: Option<(String, Value, DateTime<Utc>)> = sqlx::query_as(
            "SELECT code, scores, created_at FROM holland_results \
             WHERE student_id = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(student_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        board.holland = holland_row.map(|(code, scores, created_at)| HollandSummary {
            code,
            scores,
            created_at,
        });

        // 8) 当前规划：进度 = 打卡天数 / 规划总周数；阶段徽标 = 最近打卡匹配的阶段名
        let plan_row: Option<(Uuid, String, i32, Value)> = sqlx::query_as(
            "SELECT id, title, version, content FROM study_plans \
             WHERE student_id = $1 AND is_current \
             ORDER BY updated_at DESC LIMIT 1",
        )
        .bind(student_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        if let Some((plan_id, title, version, content)) = plan_row {
            let total_weeks = plan_total_weeks(&content);
            let (plan_days,): (i64,) = sqlx::query_as(
                "SELECT count(DISTINCT log_date) FROM plan_checkins WHERE plan_id = $1",
            )
            .bind(plan_id)
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
            let progress = ((plan_days * 100) / total_weeks.max(1)).min(100) as i32;

            let latest_key: Option<(String,)> = sqlx::query_as(
                "SELECT task_key FROM plan_checkins WHERE plan_id = $1 \
                 ORDER BY log_date DESC, created_at DESC LIMIT 1",
            )
            .bind(plan_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
            let phases = content
                .get("phases")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let phase_title = latest_key
                .and_then(|(key,)| {
                    key.split_whitespace().next().map(|head| head.to_string())
                })
                .and_then(|head| {
                    phases
                        .iter()
                        .find_map(|phase| {
                            let title = phase.get("title").and_then(Value::as_str)?;
                            // 打卡 task_key 常为阶段名缩写：双向包含视为同一阶段
                            (title.contains(&head) || head.contains(title)).then(|| title.to_string())
                        })
                })
                .or_else(|| {
                    phases
                        .first()
                        .and_then(|phase| phase.get("title"))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                });

            board.current_plan = Some(PlanSummary {
                id: plan_id,
                title,
                version,
                progress,
                phase_title,
            });
        }

        Ok(board)
    }
}

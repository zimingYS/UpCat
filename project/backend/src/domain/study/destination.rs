//! 毕业去向域：学生最终去向登记（`career_outcomes`，一学生一条，教师确认后才计入统计）。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 一条毕业去向记录。
#[derive(Debug, Clone, Serialize)]
pub struct CareerOutcome {
    pub id: Uuid,
    pub student_id: Uuid,
    pub kind: String,
    pub institution_id: Option<Uuid>,
    pub institution_name: Option<String>,
    pub company: Option<String>,
    pub position: Option<String>,
    /// `pending` 待确认 / `confirmed` 已确认 / `rejected` 已退回。
    pub status: String,
    pub reject_reason: Option<String>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

/// 教师端去向列表条目（带学生信息）。
#[derive(Debug, Clone, Serialize)]
pub struct DestinationItem {
    #[serde(flatten)]
    pub outcome: CareerOutcome,
    pub student_name: Option<String>,
    pub student_no: Option<String>,
}

/// 去向分布汇总（教师端看板 / 管理统计）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct DestinationSummary {
    pub further_study: i64,
    pub employment: i64,
    pub job_hunting: i64,
    /// 待老师确认的条数。
    pub pending: i64,
}

/// 去向 kind 合法值。
pub const OUTCOME_KINDS: [&str; 3] = ["further_study", "employment", "job_hunting"];

/// 去向仓储。
#[async_trait]
pub trait DestinationRepo: Send + Sync {
    async fn get_outcome(&self, student_id: Uuid) -> RepoResult<Option<CareerOutcome>>;

    /// 学生登记/更新去向：upsert 并重置为 `pending`（重新等待教师确认）。
    async fn upsert_outcome(
        &self,
        student_id: Uuid,
        kind: &str,
        institution_id: Option<Uuid>,
        company: Option<&str>,
        position: Option<&str>,
    ) -> RepoResult<CareerOutcome>;

    /// 教师端：全班去向列表（含学生姓名/学号）。
    async fn list_for_teacher(&self) -> RepoResult<Vec<DestinationItem>>;

    /// 教师端：确认或退回（`action` 为 `confirm` / `reject`）。
    async fn review(
        &self,
        student_id: Uuid,
        action: &str,
        reviewer_id: Uuid,
        reason: Option<&str>,
    ) -> RepoResult<CareerOutcome>;

    async fn summary(&self) -> RepoResult<DestinationSummary>;
}

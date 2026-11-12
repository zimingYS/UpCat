//! 升学规划域：目标院校（`study_targets`）、AI 规划版本树（`study_plans`）与备考打卡（`plan_checkins`）。

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 学生的一个升学/求职目标。
#[derive(Debug, Clone, Serialize)]
pub struct StudyTarget {
    pub id: Uuid,
    pub kind: String,
    pub institution_id: Option<Uuid>,
    pub institution_name: Option<String>,
    pub major_id: Option<Uuid>,
    pub major_name: Option<String>,
    pub status: String,
    pub note: Option<String>,
    /// 该目标是否已登记录取结果（`career_outcomes` 存在同校记录）。
    pub locked: bool,
    pub created_at: DateTime<Utc>,
}

/// 新建目标的输入。
#[derive(Debug, Clone)]
pub struct NewTarget {
    pub kind: String,
    pub institution_id: Option<Uuid>,
    pub major_id: Option<Uuid>,
    pub note: Option<String>,
}

/// 一份升学规划（版本树，`is_current` 全局唯一）。
#[derive(Debug, Clone, Serialize)]
pub struct StudyPlan {
    pub id: Uuid,
    pub version: i32,
    pub is_current: bool,
    pub title: String,
    /// 阶段/任务内容，结构由生成方约定（AI 产出：`{phases:[...], advice:[...]}`）。
    pub content: Value,
    pub generated_by: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

/// 一次备考打卡 / 学习时长 / 模考分。
#[derive(Debug, Clone, Serialize)]
pub struct PlanCheckin {
    pub id: Uuid,
    pub log_date: NaiveDate,
    pub task_key: String,
    pub minutes: i32,
    pub mock_score: Option<f64>,
    pub note: Option<String>,
}

/// 规划仓储。
#[async_trait]
pub trait PlanRepo: Send + Sync {
    /// 目标列表（带院校/专业名与录取登记锁定标记）。
    async fn list_targets(&self, student_id: Uuid) -> RepoResult<Vec<StudyTarget>>;

    /// 新建目标；同一 `(student, kind, institution, major)` 重复时返回 `Conflict`。
    async fn create_target(&self, student_id: Uuid, input: &NewTarget) -> RepoResult<StudyTarget>;

    /// 更新自己的目标（状态/备注）；不属于本人时返回 `NotFound`。
    async fn update_target(
        &self,
        student_id: Uuid,
        id: Uuid,
        status: Option<&str>,
        note: Option<&str>,
    ) -> RepoResult<StudyTarget>;

    async fn delete_target(&self, student_id: Uuid, id: Uuid) -> RepoResult<()>;

    /// 当前激活的规划版本。
    async fn current_plan(&self, student_id: Uuid) -> RepoResult<Option<StudyPlan>>;

    /// 保存新版本并设为当前（事务内 version+1、取消旧 current）。
    async fn save_plan(
        &self,
        student_id: Uuid,
        target_id: Option<Uuid>,
        title: &str,
        content: &Value,
        generated_by: &str,
    ) -> RepoResult<StudyPlan>;

    /// 确保存在一份可打卡的当前规划（没有则建一份手动空白规划）。
    async fn ensure_current_plan(&self, student_id: Uuid) -> RepoResult<StudyPlan>;

    /// 打卡 upsert（`plan_id + log_date + task_key` 唯一）。
    #[allow(clippy::too_many_arguments)]
    async fn upsert_checkin(
        &self,
        student_id: Uuid,
        plan_id: Uuid,
        log_date: NaiveDate,
        task_key: &str,
        minutes: i32,
        mock_score: Option<f64>,
        note: Option<&str>,
    ) -> RepoResult<PlanCheckin>;

    /// 最近 N 天打卡记录（按日期倒序）。
    async fn list_checkins(&self, student_id: Uuid, days: i32) -> RepoResult<Vec<PlanCheckin>>;
}

/// 目标 kind 合法值（与管理端标签字典一致）。
pub const TARGET_KINDS: [&str; 4] = ["kaoyan", "baoyan", "liuxue", "job"];

/// 目标状态合法值。
pub const TARGET_STATUSES: [&str; 4] = ["considering", "preparing", "submitted", "abandoned"];

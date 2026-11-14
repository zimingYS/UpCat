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
    /// 绑定的升学目标（生成时指定；手动/兜底规划为空）。
    pub target_id: Option<Uuid>,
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

/// 学生水平基准：把目标院校位次换算成「冲 / 稳 / 保」的比较尺。
///
/// 位次的两种来源按优先级排列：手填位次 > 分数插值估算。
/// 分数同样两种来源：手填分数 > 最近一次带模考分的打卡。
#[derive(Debug, Clone, Serialize)]
pub struct PlanBaseline {
    /// 基准位次（越小越好）。
    pub rank: Option<i32>,
    /// 位次来源：`manual`（手填）/ `estimated`（按分数插值）/ `none`。
    pub rank_source: String,
    /// 基准分数（考研初试量纲，0-500）。
    pub score: Option<i32>,
    /// 分数来源：`manual`（手填）/ `mock`（最近一次模考打卡）/ `none`。
    pub score_source: String,
    /// 模考分对应的打卡日期。
    pub score_date: Option<NaiveDate>,
    /// 插值估算时用到的「分数-位次」样本数（0 表示无法估算）。
    pub sample_size: i64,
}

impl PlanBaseline {
    /// 空基准：没有任何可用数据，前端回退到院校库三分位粗分。
    pub fn empty() -> Self {
        Self {
            rank: None,
            rank_source: "none".to_string(),
            score: None,
            score_source: "none".to_string(),
            score_date: None,
            sample_size: 0,
        }
    }
}

/// 规划仓储。
#[async_trait]
pub trait PlanRepo: Send + Sync {
    /// 读取手填基准（分数, 位次）。
    async fn baseline(&self, student_id: Uuid) -> RepoResult<(Option<i32>, Option<i32>)>;

    /// 写入手填基准；两个值都为 `None` 时清除。
    async fn set_baseline(
        &self,
        student_id: Uuid,
        score: Option<i32>,
        rank: Option<i32>,
    ) -> RepoResult<()>;

    /// 最近一次带模考分的打卡（日期, 分数）。
    async fn latest_mock(&self, student_id: Uuid) -> RepoResult<Option<(NaiveDate, f64)>>;

    /// 「分数 → 位次」样本曲线（按分数降序），供插值估算基准位次。
    async fn score_rank_curve(&self) -> RepoResult<Vec<(i32, i32)>>;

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

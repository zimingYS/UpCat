//! 首页聚合的领域值对象。

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use uuid::Uuid;

/// 首页个人信息（承载空值语义）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DashboardProfile {
    pub display_name: Option<String>,
    pub school_name: Option<String>,
}

/// 学生看板聚合（个人看板页全部卡片的数据源）。
///
/// 全部为只读统计；`None`/空向量承载"暂无数据"语义，由前端渲染空态。
#[derive(Debug, Clone, Default)]
pub struct StudentBoard {
    /// 升学目标：总数 / 备考中(preparing) / 已达成(submitted)。
    pub targets_total: i64,
    pub targets_preparing: i64,
    pub targets_done: i64,
    /// 累计有效打卡天数（去重 log_date）。
    pub checkin_days: i64,
    /// 模考分数序列（按日期升序，最多 20 条）。
    pub mock_scores: Vec<MockScore>,
    /// 投递总数与按状态计数（status 原值，前端映射中文）。
    pub applications_total: i64,
    pub apps_by_status: Vec<(String, i64)>,
    /// 面试总场次与近期待确认场次。
    pub interviews_total: i64,
    pub upcoming_interviews: Vec<InterviewTodo>,
    /// Offer 总数与待回应(issued)数及明细。
    pub offers_total: i64,
    pub offers_pending: Vec<OfferTodo>,
    /// 最近一次霍兰德测评；未测评为 `None`。
    pub holland: Option<HollandSummary>,
    /// 当前生效的备考规划；无规划为 `None`。
    pub current_plan: Option<PlanSummary>,
}

/// 一次模考成绩（模拟成绩走势折线的一个点）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockScore {
    pub log_date: NaiveDate,
    pub score: i32,
}

/// 待办：待确认的面试邀请。
#[derive(Debug, Clone)]
pub struct InterviewTodo {
    pub id: Uuid,
    pub round: i32,
    /// online / onsite。
    pub mode: String,
    pub scheduled_at: Option<DateTime<Utc>>,
    /// 职位标题（来自 jobs.title，投递 → 职位）。
    pub job_title: Option<String>,
    pub company: Option<String>,
}

/// 待办：待回应的 Offer。
#[derive(Debug, Clone)]
pub struct OfferTodo {
    pub id: Uuid,
    pub position: String,
    pub salary: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    /// 公司名（来自 jobs.company）。
    pub company: Option<String>,
}

/// 霍兰德测评摘要（职业测评画像卡）。
#[derive(Debug, Clone)]
pub struct HollandSummary {
    /// 兴趣代码，如 "IRC"。
    pub code: String,
    /// 六维分数（RIASEC 键值，原样透传给前端雷达图）。
    pub scores: Value,
    pub created_at: DateTime<Utc>,
}

/// 当前规划摘要（当前规划卡）。
#[derive(Debug, Clone)]
pub struct PlanSummary {
    pub id: Uuid,
    pub title: String,
    pub version: i32,
    /// 进度 = 已打卡任务数 / 规划任务总数（0-100；无任务为 0）。
    pub progress: i32,
    /// 当前所处阶段名（第一个存在未完成任务的阶段；全部完成取最后阶段）。
    pub phase_title: Option<String>,
}

//! 院校专业库领域模型与仓储端口。
//!
//! 三端共用同一份数据：
//! - 学生：浏览、筛选、收藏（`study_targets.kind = 'favorite'`）；
//! - 教师：浏览（推荐学生时参考）；
//! - 管理员：维护院校、专业与历年录取数据。
//!
//! 本模块不涉及 HTTP 与 SQL，便于独立单测。

use uuid::Uuid;

use crate::domain::tag::TagChip;

/// 院校层次（对齐 `institutions.level` CHECK 约束）。
pub const INSTITUTION_LEVELS: &[&str] = &[
    "985",
    "211",
    "double_first_class",
    "undergraduate",
    "vocational",
    "overseas",
];

/// 院校列表项。
#[derive(Debug, Clone)]
pub struct InstitutionSummary {
    pub id: Uuid,
    pub name: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: String,
    pub intro: Option<String>,
    /// 学校官网（管理端列表编辑时需要回填，避免编辑时清空）。
    pub website: Option<String>,
    /// 是否被当前学生收藏（非学生请求恒为 false）。
    pub favorited: bool,
    /// 近三年最低录取位次（最好位次，越小越好）。
    pub min_rank: Option<i32>,
    /// 位次对应年份。
    pub min_rank_year: Option<i32>,
    /// 挂在该院校上的标签（考研 / 保研 / 留学…），由管理端维护。
    pub tags: Vec<TagChip>,
}

/// 院校列表筛选条件。
#[derive(Debug, Clone, Default)]
pub struct InstitutionFilter {
    pub keyword: Option<String>,
    pub province: Option<String>,
    /// 院校层次；`all` 或空表示不限。
    pub level: Option<String>,
    /// 标签 slug 过滤（考研 / 保研 / 留学等）；空表示不限。
    /// 说明：升学路径归属统一由标签体系表达，不再按录取数据的 exam_type 过滤。
    pub tag: Option<String>,
    /// 仅看当前用户收藏的院校。
    pub favorite_only: bool,
    pub page: i64,
    pub page_size: i64,
}

/// 专业（挂院校）。
#[derive(Debug, Clone)]
pub struct Major {
    pub id: Uuid,
    pub institution_id: Uuid,
    pub name: String,
    pub category: Option<String>,
    pub keywords: Vec<String>,
    pub intro: Option<String>,
}

/// 历年录取数据（一行 = 某专业某年某考试类型）。
#[derive(Debug, Clone)]
pub struct AdmissionRecord {
    pub id: Uuid,
    pub major_id: Uuid,
    pub year: i32,
    pub exam_type: String,
    pub min_score: Option<i32>,
    pub max_score: Option<i32>,
    pub min_rank: Option<i32>,
    pub max_rank: Option<i32>,
    pub plan_count: Option<i32>,
    pub applied_count: Option<i32>,
}

/// 新建/更新院校命令。
#[derive(Debug, Clone)]
pub struct UpsertInstitution {
    pub name: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: String,
    pub website: Option<String>,
    pub intro: Option<String>,
}

/// 新建/更新专业命令。
#[derive(Debug, Clone)]
pub struct UpsertMajor {
    pub institution_id: Uuid,
    pub name: String,
    pub category: Option<String>,
    pub keywords: Vec<String>,
    pub intro: Option<String>,
}

pub use crate::domain::ports::InstitutionRepo;

/// 院校详情：院校 + 全部专业（专业带最近一年最好位次摘要）。
#[derive(Debug, Clone)]
pub struct InstitutionDetail {
    pub id: Uuid,
    pub name: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: String,
    pub website: Option<String>,
    pub intro: Option<String>,
    pub favorited: bool,
    pub majors: Vec<MajorSummary>,
    /// 院校标签（考研 / 保研 / 留学…）。
    pub tags: Vec<TagChip>,
}

/// 专业摘要（含最近一年录取概况，供详情页卡片展示）。
#[derive(Debug, Clone)]
pub struct MajorSummary {
    pub id: Uuid,
    pub name: String,
    pub category: Option<String>,
    pub intro: Option<String>,
    pub keywords: Vec<String>,
    /// 最近一年最好位次。
    pub latest_min_rank: Option<i32>,
    /// 位次年份。
    pub latest_year: Option<i32>,
}

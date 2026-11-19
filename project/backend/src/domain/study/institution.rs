//! 院校专业库领域模型与仓储端口。
//!
//! 三端共用同一份数据：
//! - 学生：浏览、筛选、收藏（`study_targets.kind = 'favorite'`）；
//! - 教师：浏览（推荐学生时参考）；
//! - 管理员：维护院校、专业与历年录取数据。
//!
//! 本模块不涉及 HTTP 与 SQL，便于独立单测。

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;
use crate::domain::tag::TagChip;

/// 录取数据合法的升学类型（对齐 `admission_records.exam_type` CHECK 约束）。
pub const ADMISSION_EXAM_TYPES: &[&str] = &["kaoyan", "baoyan", "liuxue"];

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
    /// 校徽相对路径（前端静态资源 /school-logos/*），NULL = 未设置。
    pub logo_url: Option<String>,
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
    /// 招生专业数（列表聚合列）。
    pub major_count: i64,
    /// 分数线组数 = 不同（年份, 升学类型）组合数，跨全部专业聚合。
    pub line_groups: i64,
}

/// AI 院校库检索命中（`/internal/tools/schools` 回调专用，字段面向提示词装配）。
///
/// 与 [`InstitutionSummary`] 的区别：不携带收藏/标签等 UI 状态，
/// 但额外带「最近一条有分数的录取记录」——模型回答分数线/位次问题的直接依据。
#[derive(Debug, Clone)]
pub struct SchoolHit {
    pub institution_id: Uuid,
    pub name: String,
    pub level: String,
    pub province: Option<String>,
    pub city: Option<String>,
    /// 院校名与提问的 `word_similarity` 相似度（0~1），用于排序与前端展示。
    pub score: f32,
    /// 全校近年最低录取位次（最好位次）与对应年份。
    pub min_rank: Option<i32>,
    pub min_rank_year: Option<i32>,
    /// 最近一条有分数的录取记录：专业名 / 考试类型 / 年份 / 最低分。
    pub latest_major: Option<String>,
    pub latest_exam_type: Option<String>,
    pub latest_year: Option<i32>,
    pub latest_min_score: Option<i32>,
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
    /// 录取人数（报录比 = 报名 / 录取，由前端实时计算）。
    pub admitted_count: Option<i32>,
    /// 备注（海外院校记 GPA / 语言要求等）。
    pub note: Option<String>,
}

/// 分数线整组替换的单行命令（管理端）。
#[derive(Debug, Clone)]
pub struct NewAdmission {
    pub year: i32,
    pub exam_type: String,
    /// 复试线。
    pub min_score: Option<i32>,
    pub applied_count: Option<i32>,
    pub admitted_count: Option<i32>,
    pub note: Option<String>,
}

/// 管理端院校库页头统计：各层次院校数 + 可选省份列表。
#[derive(Debug, Clone, Default)]
pub struct InstitutionAdminStats {
    pub total: i64,
    pub l985: i64,
    pub l211: i64,
    pub double_first_class: i64,
    /// 双非 = 本科 + 专科。
    pub double_non: i64,
    pub overseas: i64,
    /// 去重后的省份列表（地区下拉数据源）。
    pub provinces: Vec<String>,
}

/// 新建/更新院校命令。
#[derive(Debug, Clone)]
pub struct UpsertInstitution {
    pub name: String,
    /// 校徽相对路径。
    pub logo_url: Option<String>,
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
    /// 学位类型（学硕 / 专硕…）。
    pub degree_type: Option<String>,
    pub keywords: Vec<String>,
    pub intro: Option<String>,
}

/// 院校专业库仓储端口。
#[async_trait::async_trait]
pub trait InstitutionRepo: Send + Sync {
    /// 分页筛选院校列表；`viewer_id` 用于携带收藏状态（非学生可传 None）。
    async fn list_institutions(
        &self,
        filter: &InstitutionFilter,
        viewer_id: Option<Uuid>,
    ) -> RepoResult<(Vec<InstitutionSummary>, i64)>;

    /// 院校详情（含全部专业）。
    async fn get_institution(
        &self,
        id: Uuid,
        viewer_id: Option<Uuid>,
    ) -> RepoResult<Option<InstitutionDetail>>;

    /// 某专业历年录取数据（按年份倒序）。
    async fn list_admissions(&self, major_id: Uuid) -> RepoResult<Vec<AdmissionRecord>>;

    /// 管理员：新建院校（名称唯一，冲突返回 Conflict）。
    async fn create_institution(&self, cmd: &UpsertInstitution) -> RepoResult<Uuid>;

    /// 管理员：更新院校。
    async fn update_institution(&self, id: Uuid, cmd: &UpsertInstitution) -> RepoResult<()>;

    /// 管理员：删除院校（级联删除专业与录取数据）。
    async fn delete_institution(&self, id: Uuid) -> RepoResult<()>;

    /// 管理员：新建专业（同校同名冲突返回 Conflict）。
    async fn create_major(&self, cmd: &UpsertMajor) -> RepoResult<Uuid>;

    /// 管理员：更新专业（不改所属院校）。
    async fn update_major(&self, id: Uuid, cmd: &UpsertMajor) -> RepoResult<()>;

    /// 管理员：删除专业。
    async fn delete_major(&self, id: Uuid) -> RepoResult<()>;

    /// 管理员：整组替换某专业的历年分数线（事务内先删后插）。
    async fn replace_admissions(&self, major_id: Uuid, rows: &[NewAdmission]) -> RepoResult<()>;

    /// 管理端页头统计：各层次院校数与省份列表。
    async fn admin_stats(&self) -> RepoResult<InstitutionAdminStats>;

    /// 学生：收藏/取消收藏院校（toggle），返回操作后的收藏状态。
    async fn toggle_favorite(&self, student_id: Uuid, institution_id: Uuid) -> RepoResult<bool>;

    /// 学生：收藏列表（升序按收藏时间）。
    async fn list_favorites(&self, student_id: Uuid) -> RepoResult<Vec<InstitutionSummary>>;

    /// AI 内网检索：按提问文本在院校名上做 `word_similarity`（院校名出现在问题里即命中），
    /// 并携带最近的录取位次/分数摘要。无角色校验——调用方必须走内网令牌路由。
    async fn search_for_ai(&self, query: &str, limit: i64) -> RepoResult<Vec<SchoolHit>>;
}

/// 院校详情：院校 + 全部专业（专业带最近一年最好位次摘要）。
#[derive(Debug, Clone)]
pub struct InstitutionDetail {
    pub id: Uuid,
    pub name: String,
    /// 校徽相对路径。
    pub logo_url: Option<String>,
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
    /// 学位类型（学硕 / 专硕…）。
    pub degree_type: Option<String>,
    pub intro: Option<String>,
    pub keywords: Vec<String>,
    /// 最近一年最好位次。
    pub latest_min_rank: Option<i32>,
    /// 位次年份。
    pub latest_year: Option<i32>,
    /// 分数线条数（抽屉专业列表展示「N 条分数线」）。
    pub admission_count: i64,
    pub updated_at: Option<DateTime<Utc>>,
}

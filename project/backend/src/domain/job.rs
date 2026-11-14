//! 招聘职位领域模型与仓储端口。
//!
//! 闭环：标签管理（`tags.kind = 'job_category'`）→ 管理端发布职位（绑定 `job_tags`）
//! → 学生端职位广场按同一份标签字典筛选。
//!
//! - `jobs`：职位主体，`status` 三态 `draft / published / closed`；
//! - `job_tags`：职位与标签多对多，分类唯一真值（无冗余列）。
//!
//! 本模块不涉及 HTTP 与 SQL，便于独立单测。

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::ports::{PageResult, RepoResult, StateOutcome};
use crate::domain::tag::TagChip;

/// 职位状态：草稿（仅管理端可见）。
pub const STATUS_DRAFT: &str = "draft";
/// 职位状态：已发布（学生端可见）。
pub const STATUS_PUBLISHED: &str = "published";
/// 职位状态：已下架（历史投递保留，学生端不再展示）。
pub const STATUS_CLOSED: &str = "closed";

/// 状态取值是否合法。
pub fn is_valid_status(status: &str) -> bool {
    matches!(status, STATUS_DRAFT | STATUS_PUBLISHED | STATUS_CLOSED)
}

/// 职位（列表与详情共用；标签为 `job_tags` 关联结果）。
#[derive(Debug, Clone)]
pub struct JobRecord {
    pub id: Uuid,
    pub title: String,
    pub company: String,
    /// 公司头像地址（同公司职位共享；None 时前端回退品牌图/首字占位）。
    pub company_logo: Option<String>,
    pub employment_type: Option<String>,
    pub location: Option<String>,
    pub salary_min: Option<i32>,
    pub salary_max: Option<i32>,
    pub degree_required: Option<String>,
    pub skills: Vec<String>,
    pub description: String,
    pub status: String,
    pub published_at: Option<DateTime<Utc>>,
    pub deadline: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub publisher_id: Uuid,
    /// 发布人账号名（管理端看板区分「我 / 他人」用）。
    pub publisher_name: Option<String>,
    /// 关联标签（按 `tags.sort` 排序）。
    pub tags: Vec<TagChip>,
    /// 详情页浏览计数（学生端打开详情 +1）。
    pub view_count: i64,
    /// 有效投递数（不含已撤回）。
    pub application_count: i64,
}

impl JobRecord {
    /// 薪资格式化文案，如 `20-40K` / `面议`。
    pub fn salary_text(&self) -> String {
        match (self.salary_min, self.salary_max) {
            (Some(min), Some(max)) => format!("{min}-{max}K"),
            (Some(min), None) => format!("{min}K 起"),
            (None, Some(max)) => format!("{max}K 以内"),
            (None, None) => "面议".to_string(),
        }
    }
}

/// 职位筛选条件。
#[derive(Debug, Clone, Default)]
pub struct JobFilter {
    /// 标题 / 公司模糊匹配。
    pub keyword: Option<String>,
    /// 标签 slug（`job_category` 分类下）。
    pub tag: Option<String>,
    /// 状态；`None` 表示不限（仅管理端 / 教师端可传）。
    pub status: Option<String>,
    /// 排序：`newest`（默认）/ `salary`（按最高薪资倒序）/ `hot`（临近截止优先）。
    pub sort: Option<String>,
    /// 工作城市精确匹配（`jobs.location`）。
    pub city: Option<String>,
    /// 职位类型精确匹配（全职 / 实习等，`jobs.employment_type`）。
    pub employment_type: Option<String>,
    /// 月薪档下界（K，含）；由 `salary_band` 解析而来。
    pub salary_floor: Option<i32>,
    /// 月薪档上界（K，不含）。
    pub salary_ceil: Option<i32>,
    /// 发布人精确过滤；`None` 表示不限。教师端选「我发布的」时由服务层强制填本人 id。
    pub publisher_id: Option<Uuid>,
    /// 非管理员可见性收窄：只返回「本人发布的全部状态 + 其他人已发布」的职位。
    /// 教师端浏览全站职位时由服务层注入本人 id，`None` 表示不做收窄（管理员 / 学生端公开列表）。
    pub visible_to: Option<Uuid>,
    pub page: u32,
    pub page_size: u32,
}

impl JobFilter {
    /// 归一化分页（页码至少 1，页大小 1~100，默认 12）。
    pub fn normalized(mut self) -> Self {
        let page_size = if (1..=100).contains(&self.page_size) {
            self.page_size
        } else {
            12
        };
        self.page = self.page.max(1);
        self.page_size = page_size;
        self.keyword = self
            .keyword
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty());
        self.tag = self
            .tag
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty() && t != "all");
        self.status = self
            .status
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.sort = self
            .sort
            .map(|s| s.trim().to_string())
            .filter(|s| matches!(s.as_str(), "newest" | "salary" | "hot"));
        self.city = self
            .city
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty());
        self.employment_type = self
            .employment_type
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        self
    }
}

/// 月薪档取值 → `(下界含, 上界不含)`。
///
/// 档位按「起薪 `COALESCE(salary_min, salary_max)`」划分，面议（NULL）不落入任何档：
/// `0-8` → 8K 以下；`8-15`；`15-25`；`25-` → 25K 以上。
pub fn salary_band_range(band: &str) -> Option<(i32, i32)> {
    match band {
        "0-8" => Some((0, 8)),
        "8-15" => Some((8, 15)),
        "15-25" => Some((15, 25)),
        "25-" => Some((25, i32::MAX)),
        _ => None,
    }
}

/// 新建 / 更新职位命令。
#[derive(Debug, Clone)]
pub struct JobInput {
    pub title: String,
    pub company: String,
    /// 公司头像地址；写入时按公司名同步到同公司的其他职位。
    pub company_logo: Option<String>,
    pub employment_type: Option<String>,
    pub location: Option<String>,
    pub salary_min: Option<i32>,
    pub salary_max: Option<i32>,
    pub degree_required: Option<String>,
    pub skills: Vec<String>,
    pub description: String,
    pub deadline: Option<NaiveDate>,
    /// 绑定的职位分类标签 id（只接受 `kind = 'job_category'` 的标签）。
    pub tag_ids: Vec<Uuid>,
}

/// 管理端看板统计。
#[derive(Debug, Clone, Default)]
pub struct JobStats {
    pub total: i64,
    pub published: i64,
    pub draft: i64,
    pub closed: i64,
    /// 已发布但截止日期已过（「已截止」tab）。
    pub expired: i64,
    /// 全部职位的有效投递总数（不含已撤回）。
    pub total_applications: i64,
    /// 全部职位浏览总数。
    pub total_views: i64,
}

/// 单个筛选项及其在**全部已发布职位**中的计数（分面统计）。
#[derive(Debug, Clone)]
pub struct FacetItem {
    /// 展示名（城市名 / 类型名 / 分类名 / 档位标签）。
    pub name: String,
    /// 回传给筛选参数的 key（城市与类型用原值，分类用 slug，档位用 `0-8` 等）。
    pub key: String,
    pub count: i64,
}

/// 学生端职位广场左侧筛选的分面统计（全部以已发布职位为分母）。
#[derive(Debug, Clone, Default)]
pub struct JobFacets {
    /// 已发布职位总数。
    pub total: i64,
    /// 岗位类目（`job_category` 标签，按计数倒序）。
    pub categories: Vec<FacetItem>,
    /// 工作城市（按计数倒序）。
    pub cities: Vec<FacetItem>,
    /// 月薪档（固定顺序 0-8 / 8-15 / 15-25 / 25-）。
    pub salary_bands: Vec<FacetItem>,
    /// 职位类型（全职 / 实习…，按计数倒序）。
    pub employment_types: Vec<FacetItem>,
}

/// 职位仓储端口。
#[async_trait::async_trait]
pub trait JobRepo: Send + Sync {
    /// 分页列出职位；`filter.status` 为 `None` 时返回全部状态，
    /// `filter.publisher_id` 精确限定发布人，`filter.visible_to` 做非管理员可见性收窄。
    async fn list_jobs(&self, filter: &JobFilter) -> RepoResult<PageResult<JobRecord>>;

    /// 单条职位（含标签），不存在返回 `None`。
    async fn find_job(&self, id: Uuid) -> RepoResult<Option<JobRecord>>;

    /// 浏览计数 +1；`published_only = true` 时仅已发布职位生效。
    async fn bump_view_count(&self, id: Uuid, published_only: bool) -> RepoResult<()>;

    /// 新建职位（含标签绑定，事务内完成）。
    async fn create_job(
        &self,
        publisher_id: Uuid,
        input: &JobInput,
        status: &str,
    ) -> RepoResult<Uuid>;

    /// 更新职位（含标签覆盖式重绑）。
    async fn update_job(&self, id: Uuid, input: &JobInput) -> RepoResult<StateOutcome>;

    /// 变更状态；发布时回填 `published_at`（仅首次）。
    async fn set_job_status(&self, id: Uuid, status: &str) -> RepoResult<StateOutcome>;

    /// 物理删除职位（`job_tags` 级联）。
    async fn delete_job(&self, id: Uuid) -> RepoResult<bool>;

    /// 各状态数量统计；两个 `None` 时统计全站，
    /// `visible_to` 用于教师「全站视角」下把不可见的他人草稿排除在计数之外。
    async fn job_stats(
        &self,
        publisher_id: Option<Uuid>,
        visible_to: Option<Uuid>,
    ) -> RepoResult<JobStats>;

    /// 学生端筛选分面：类目 / 城市 / 月薪档 / 职位类型在已发布职位中的计数。
    async fn job_facets(&self) -> RepoResult<JobFacets>;
}

#[cfg(test)]
mod salary_band_tests {
    use super::salary_band_range;

    #[test]
    fn band_bounds_are_low_inclusive_high_exclusive() {
        assert_eq!(salary_band_range("0-8"), Some((0, 8)));
        assert_eq!(salary_band_range("8-15"), Some((8, 15)));
        assert_eq!(salary_band_range("15-25"), Some((15, 25)));
        assert_eq!(salary_band_range("25-"), Some((25, i32::MAX)));
    }

    #[test]
    fn unknown_band_is_rejected() {
        assert_eq!(salary_band_range("30-40"), None);
        assert_eq!(salary_band_range(""), None);
        assert_eq!(salary_band_range("abc"), None);
    }
}

//! AI 分析报告领域模型与仓储端口。
//!
//! 报告只承载**聚合统计**，
//! 不含任何学生个人信息原文（隐私红线由生成侧的取数口径保证）。
//!
//! 状态与 `tasks.status` 对齐：`pending` → `running` → `done` / `failed`。
//! `engine` 记录生成引擎：`rule`（聚合模板，未配置模型时）/ `llm`（大模型），
//! 接入模型后历史报告仍可区分口径。

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 报告记录。
#[derive(Debug, Clone)]
pub struct ReportRecord {
    pub id: Uuid,
    pub title: String,
    /// `employment` 就业质量 / `ability` 能力画像 / `market` 市场需求
    pub kind: String,
    /// `platform` / `grade` / `class` / `major`
    pub scope: String,
    pub scope_value: Option<String>,
    /// `pending` / `running` / `done` / `failed`
    pub status: String,
    /// `rule` / `llm`
    pub engine: String,
    pub summary: String,
    /// Markdown 正文
    pub content: String,
    /// 生成时刻的聚合指标快照
    pub metrics: Value,
    pub error: Option<String>,
    /// 生成者 user_id（教师端鉴权与归属展示）
    pub generated_by: Option<Uuid>,
    /// 生成者显示名（列表 / 详情徽章展示，不用于鉴权）
    pub generated_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

/// 报告列表过滤。
#[derive(Debug, Clone, Default)]
pub struct ReportFilter {
    /// 标题 / 摘要模糊搜索
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub kind: Option<String>,
    /// 限定生成者（教师端只看自己生成的报告；admin 不传 = 全量）
    pub generated_by: Option<Uuid>,
    pub page: u32,
    pub page_size: u32,
}

/// 报告看板统计。
#[derive(Debug, Clone, Default)]
pub struct ReportStats {
    pub total: i64,
    pub done: i64,
    pub running: i64,
    pub failed: i64,
}

/// 口径内学生群像聚合（生成报告与详情统计行的唯一数据源）。
///
/// 只含聚合数字，不含任何个人信息原文——隐私红线与报告正文一致。
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct CohortStats {
    /// 口径内学生总数
    pub students: i64,
    /// 已确认的去向登记数（含就业与升学）
    pub destinations: i64,
    /// 就业登记（confirmed + employment）
    pub employment: i64,
    /// 升学登记（confirmed + further_study）
    pub further_study: i64,
    /// 有效投递次数（不含已撤回）
    pub applications: i64,
    /// 已授 Offer（含已接受）
    pub offers: i64,
}

/// 生成请求。
#[derive(Debug, Clone)]
pub struct ReportDraft {
    pub title: String,
    pub kind: String,
    pub scope: String,
    pub scope_value: Option<String>,
    /// 生成引擎：`None`/`rule` 走确定性模板；`llm` 调用 AI 服务润色（不可用时自动降级）。
    pub engine: Option<String>,
}

/// 统计范围的可选项（年级 / 班级 / 专业 / 指导老师）。
///
/// 让教师在生成报告时**从真实台账里选**，而不是手工敲「2023级」「软工2303班」，
/// 避免拼错导致口径为空。`students` 是该口径下的学生数，用来提前告知覆盖率。
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ScopeOption {
    /// 传回 generate 接口的 `scope_value`（指导老师为 user_id）
    pub value: String,
    /// 展示文案（指导老师为姓名）
    pub label: String,
    /// 该口径下的学生数
    pub students: i64,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ScopeOptions {
    /// 口径内学生总数（不筛选时的基数）
    pub total_students: i64,
    pub grades: Vec<ScopeOption>,
    pub classes: Vec<ScopeOption>,
    pub majors: Vec<ScopeOption>,
    /// 仅管理端返回（教师端只能看自己，所以为空）
    pub advisors: Vec<ScopeOption>,
}

/// 报告仓储端口。
#[async_trait::async_trait]
pub trait ReportRepo: Send + Sync {
    async fn list(&self, filter: &ReportFilter) -> RepoResult<Vec<ReportRecord>>;
    async fn count(&self, filter: &ReportFilter) -> RepoResult<i64>;
    async fn find(&self, id: Uuid) -> RepoResult<Option<ReportRecord>>;
    /// 落一条 `running` 记录（生成开始），返回 id。
    async fn create(
        &self,
        draft: &ReportDraft,
        generated_by: Uuid,
        task_id: Option<Uuid>,
    ) -> RepoResult<Uuid>;
    /// 生成完成：写正文、摘要、指标快照与引擎标识。
    async fn finish(
        &self,
        id: Uuid,
        engine: &str,
        summary: &str,
        content: &str,
        metrics: &Value,
    ) -> RepoResult<()>;
    /// 生成失败。
    async fn fail(&self, id: Uuid, error: &str) -> RepoResult<()>;
    async fn delete(&self, id: Uuid) -> RepoResult<()>;
    /// 看板统计；`generated_by` 传入时只统计该生成者的报告（教师端口径）。
    async fn stats(&self, generated_by: Option<Uuid>) -> RepoResult<ReportStats>;
    /// 口径内学生群像聚合：按统计范围收窄，教师视角额外按指导关系过滤。
    ///
    /// - `scope`：`platform` / `grade` / `class` / `major`
    /// - `scope_value`：非 platform 范围的具体值
    /// - `advisor`：教师 user_id；admin 传 None 看全量
    async fn cohort(
        &self,
        scope: &str,
        scope_value: Option<&str>,
        advisor: Option<Uuid>,
    ) -> RepoResult<CohortStats>;

    /// 可选的统计范围：按年级 / 班级 / 专业分组统计学生数，
    /// `advisor` 传入时只统计该教师名下学生（教师端口径）。
    async fn scope_options(&self, advisor: Option<Uuid>) -> RepoResult<ScopeOptions>;
}

/// 允许的报告类型 / 范围 / 状态。
pub const REPORT_KINDS: [&str; 3] = ["employment", "ability", "market"];
pub const REPORT_SCOPES: [&str; 4] = ["platform", "grade", "class", "major"];
pub const REPORT_STATUSES: [&str; 4] = ["pending", "running", "done", "failed"];

impl ReportDraft {
    /// 校验并规范化；返回可直接入库的草稿。
    pub fn normalize(self) -> Result<Self, &'static str> {
        let title = self.title.trim().to_string();
        if title.is_empty() {
            return Err("报告标题不能为空");
        }
        if title.chars().count() > 80 {
            return Err("报告标题不能超过 80 字");
        }
        let kind = self.kind.trim().to_string();
        let kind = if kind.is_empty() {
            "employment".to_string()
        } else {
            kind
        };
        if !REPORT_KINDS.contains(&kind.as_str()) {
            return Err("报告类型只允许 employment / ability / market");
        }
        let scope = self.scope.trim().to_string();
        let scope = if scope.is_empty() {
            "platform".to_string()
        } else {
            scope
        };
        if !REPORT_SCOPES.contains(&scope.as_str()) {
            return Err("统计范围只允许 platform / grade / class / major");
        }
        let scope_value = self
            .scope_value
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        // 非全平台范围必须给出具体值，否则聚合 SQL 无从收窄。
        if scope != "platform" && scope_value.is_none() {
            return Err("按年级 / 班级 / 专业统计时必须填写具体范围值");
        }
        let engine = match self.engine.as_deref().map(str::trim) {
            Some("llm") => Some("llm".to_string()),
            Some("rule") | None => None,
            Some(_) => return Err("生成引擎只允许 rule / llm"),
        };
        Ok(ReportDraft {
            title,
            kind,
            scope,
            scope_value,
            engine,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(kind: &str, scope: &str, value: Option<&str>) -> ReportDraft {
        ReportDraft {
            title: " 2025 届就业质量分析 ".into(),
            kind: kind.into(),
            scope: scope.into(),
            scope_value: value.map(|v| v.to_string()),
            engine: None,
        }
    }

    #[test]
    fn normalize_trims_and_defaults() {
        let d = draft("", "", None).normalize().expect("全平台默认应放行");
        assert_eq!(d.title, "2025 届就业质量分析");
        assert_eq!(d.kind, "employment");
        assert_eq!(d.scope, "platform");
    }

    #[test]
    fn normalize_requires_scope_value_for_narrowed_scope() {
        assert!(draft("ability", "grade", None).normalize().is_err());
        assert!(
            draft("ability", "grade", Some("2025 届"))
                .normalize()
                .is_ok()
        );
    }

    #[test]
    fn normalize_rejects_unknown_kind() {
        assert!(draft("unknown", "platform", None).normalize().is_err());
    }

    #[test]
    fn normalizes_engine_or_rejects_unknown() {
        let mut llm = draft("employment", "platform", None);
        llm.engine = Some("llm".into());
        assert_eq!(llm.normalize().unwrap().engine.as_deref(), Some("llm"));
        assert!(
            draft("employment", "platform", None)
                .normalize()
                .unwrap()
                .engine
                .is_none()
        );
        let mut bad = draft("employment", "platform", None);
        bad.engine = Some("gpt".into());
        assert!(bad.normalize().is_err());
    }
}

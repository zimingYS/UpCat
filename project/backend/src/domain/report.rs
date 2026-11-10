//! AI 分析报告领域模型与仓储端口。
//!
//! 对应 `docs/rebuild/06-功能实现方案.md` §6.6：报告只承载**聚合统计**，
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

/// 生成请求。
#[derive(Debug, Clone)]
pub struct ReportDraft {
    pub title: String,
    pub kind: String,
    pub scope: String,
    pub scope_value: Option<String>,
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
    async fn stats(&self) -> RepoResult<ReportStats>;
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
        Ok(ReportDraft {
            title,
            kind,
            scope,
            scope_value,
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
}

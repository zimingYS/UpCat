//! AI 分析报告用例编排。
//!
//! 生成策略（分两步走，接口形状不变）：
//! 1. **当前（rule 引擎）**：读取大盘与简历的真实聚合指标，用确定性模板生成 Markdown。
//!    不依赖外部模型，接口秒级返回，数字全部来自业务表。
//! 2. **接入大模型后（llm 引擎）**：同一份 `metrics` 作为 prompt 的唯一数据来源，
//!    生成结果写回同一条记录，`engine` 字段标记为 `llm`，历史报告口径不受影响。
//!
//! 隐私约束：`metrics` 只含聚合数字，不含学生姓名、联系方式等个人信息原文。

use std::sync::Arc;

use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::report::{ReportDraft, ReportFilter, ReportRecord, ReportRepo, ReportStats};
use crate::domain::resume::ResumeRepo;
use crate::domain::stats::{AdminOverview, StatsRepo};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct ReportService {
    reports: Arc<dyn ReportRepo>,
    stats: Arc<dyn StatsRepo>,
    resumes: Arc<dyn ResumeRepo>,
}

impl ReportService {
    pub fn new(
        reports: Arc<dyn ReportRepo>,
        stats: Arc<dyn StatsRepo>,
        resumes: Arc<dyn ResumeRepo>,
    ) -> Self {
        Self {
            reports,
            stats,
            resumes,
        }
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: ReportFilter,
    ) -> Result<(Vec<ReportRecord>, i64), AppError> {
        require_admin(actor)?;
        let items = self.reports.list(&filter).await.map_err(map_repo_error)?;
        let total = self.reports.count(&filter).await.map_err(map_repo_error)?;
        Ok((items, total))
    }

    pub async fn get(&self, actor: &CurrentUser, id: Uuid) -> Result<ReportRecord, AppError> {
        require_admin(actor)?;
        self.reports
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("报告不存在"))
    }

    pub async fn stats(&self, actor: &CurrentUser) -> Result<ReportStats, AppError> {
        require_admin(actor)?;
        self.reports.stats().await.map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        self.reports.delete(id).await.map_err(map_repo_error)
    }

    /// 生成报告：先落 `running` 记录，再取数、生成、回写 `done`。
    ///
    /// 取数失败时把记录标成 `failed` 并返回错误，避免库里留下永久 `running` 的僵尸报告。
    pub async fn generate(
        &self,
        actor: &CurrentUser,
        draft: ReportDraft,
    ) -> Result<ReportRecord, AppError> {
        require_admin(actor)?;
        let draft = draft
            .normalize()
            .map_err(|msg| AppError::validation(msg.to_string()))?;

        let id = self
            .reports
            .create(&draft, actor.user_id, None)
            .await
            .map_err(map_repo_error)?;

        let metrics = match self.collect_metrics().await {
            Ok(metrics) => metrics,
            Err(err) => {
                let _ = self.reports.fail(id, "聚合取数失败").await;
                return Err(err);
            }
        };

        let (summary, content) = render(&draft, &metrics);
        if let Err(err) = self
            .reports
            .finish(id, "rule", &summary, &content, &metrics)
            .await
        {
            let _ = self.reports.fail(id, "报告写入失败").await;
            return Err(map_repo_error(err));
        }

        self.reports
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("报告不存在"))
    }

    /// 取数：大盘聚合 + 简历统计。只取聚合值，不取任何个人信息。
    async fn collect_metrics(&self) -> Result<serde_json::Value, AppError> {
        let overview = self.stats.overview().await.map_err(map_repo_error)?;
        let resumes = self.resumes.stats().await.map_err(map_repo_error)?;
        Ok(json!({
            "overview": overview,
            "resumes": {
                "total": resumes.total,
                "pending": resumes.pending,
                "approved": resumes.approved,
                "needs_revision": resumes.needs_revision,
                "draft": resumes.draft,
            }
        }))
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "report admin operation denied");
        Err(AppError::forbidden("仅管理员可生成与查看分析报告"))
    }
}

// ---- 模板生成 ----

fn render(draft: &ReportDraft, metrics: &serde_json::Value) -> (String, String) {
    let overview: AdminOverview = serde_json::from_value(
        metrics
            .get("overview")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    )
    .unwrap_or_default();
    let resume_total = get_i64(metrics, &["resumes", "total"]);
    let resume_pending = get_i64(metrics, &["resumes", "pending"]);
    let resume_approved = get_i64(metrics, &["resumes", "approved"]);
    let resume_revision = get_i64(metrics, &["resumes", "needs_revision"]);

    let scope_text = match draft.scope.as_str() {
        "platform" => "全平台".to_string(),
        "grade" => format!("{} 届", draft.scope_value.clone().unwrap_or_default()),
        "class" => format!("{} 班", draft.scope_value.clone().unwrap_or_default()),
        "major" => format!("{} 专业", draft.scope_value.clone().unwrap_or_default()),
        _ => "全平台".to_string(),
    };

    let mut body = String::new();
    body.push_str(&format!("# {}\n\n", draft.title));
    body.push_str(&format!(
        "> 统计范围：{scope_text} ｜ 生成时间：{} ｜ 引擎：聚合模板（rule，未接入大模型）\n\n",
        Utc::now().format("%Y-%m-%d %H:%M")
    ));
    body.push_str("> 本报告所有数字均来自业务表实时聚合，不含任何学生个人信息。\n\n");

    match draft.kind.as_str() {
        "ability" => {
            body.push_str("## 一、简历审核概况\n\n");
            body.push_str("| 指标 | 数值 |\n| --- | --- |\n");
            body.push_str(&format!("| 简历总量 | {resume_total} |\n"));
            body.push_str(&format!("| 待审核 | {resume_pending} |\n"));
            body.push_str(&format!("| 已通过 | {resume_approved} |\n"));
            body.push_str(&format!("| 需修改 | {resume_revision} |\n"));
            body.push_str(&format!(
                "| 审核通过率 | {} |\n\n",
                ratio(resume_approved, resume_approved + resume_revision)
            ));

            body.push_str("## 二、问题诊断\n\n");
            if resume_total == 0 {
                body.push_str("- 暂无简历数据，需先开放学生端简历填写入口并完成首次提交。\n");
            } else {
                if resume_pending > 0 {
                    body.push_str(&format!(
                        "- 待审积压 {resume_pending} 份，审核队列是当前瓶颈；建议设定 3 个工作日内出结论的时限。\n"
                    ));
                }
                if resume_revision > 0 {
                    body.push_str(&format!(
                        "- {resume_revision} 份简历因材料不足被退回，需在指导中明确量化成果与项目角色的写法。\n"
                    ));
                }
                if resume_approved > 0 {
                    body.push_str(&format!(
                        "- 已通过 {resume_approved} 份，可直接进入投递推荐池。\n"
                    ));
                }
            }

            body.push_str("\n## 三、改进建议\n\n");
            body.push_str("1. 把「项目经历是否可量化」作为审核的第一道检查项，减少反复退回。\n");
            body.push_str("2. 对退回简历附带具体修改示例，而不是只写「内容不够」。\n");
            body.push_str("3. 审核结论沉淀为模板化意见，后续可按专业统计高频问题。\n");
        }
        "market" => {
            body.push_str("## 一、职位供给结构\n\n");
            body.push_str("| 指标 | 数值 |\n| --- | --- |\n");
            body.push_str(&format!("| 职位总量 | {} |\n", overview.jobs.total));
            body.push_str(&format!("| 在招职位 | {} |\n", overview.jobs.published));
            body.push_str(&format!(
                "| 草稿 / 已下架 | {} / {} |\n\n",
                overview.jobs.draft, overview.jobs.closed
            ));

            body.push_str("## 二、类目分布\n\n");
            if overview.job_categories.is_empty() {
                body.push_str("- 暂无已分类职位，建议先完成职位类目标注。\n");
            } else {
                body.push_str("| 类目 | 在招职位数 |\n| --- | --- |\n");
                for category in &overview.job_categories {
                    body.push_str(&format!("| {} | {} |\n", category.name, category.count));
                }
                body.push('\n');
            }

            body.push_str("## 三、研判\n\n");
            if overview.jobs.published == 0 {
                body.push_str("- 当前无在招职位，市场需求侧无有效供给，任何匹配分析都缺乏样本。\n");
            } else {
                body.push_str(&format!(
                    "- 在招职位 {} 个，覆盖 {} 个类目；类目越集中，课程与实训资源的投放越应该向头部类目倾斜。\n",
                    overview.jobs.published,
                    overview.job_categories.len()
                ));
            }
            body.push_str("- 建议每月刷新一次类目分布，与上一周期对比观察结构性变化。\n");
        }
        _ => {
            body.push_str("## 一、总体规模\n\n");
            body.push_str("| 指标 | 数值 |\n| --- | --- |\n");
            body.push_str(&format!(
                "| 注册账号 | {}（学生 {} / 教师 {} / 管理员 {}）|\n",
                overview.users.total,
                overview.users.students,
                overview.users.teachers,
                overview.users.admins
            ));
            body.push_str(&format!(
                "| 在招职位 | {}（已发布 {} / 草稿 {} / 已下架 {}）|\n",
                overview.jobs.total,
                overview.jobs.published,
                overview.jobs.draft,
                overview.jobs.closed
            ));
            body.push_str(&format!("| 简历总量 | {resume_total} |\n"));
            body.push_str(&format!(
                "| 投递总量 | {} |\n\n",
                overview.applications.total
            ));

            body.push_str("## 二、转化链路\n\n");
            body.push_str("| 环节 | 数量 | 相对上一环节 |\n| --- | --- | --- |\n");
            body.push_str(&format!("| 投递 | {} | — |\n", overview.applications.total));
            body.push_str(&format!(
                "| 筛选中 | {} | {} |\n",
                overview.applications.screening,
                ratio(overview.applications.screening, overview.applications.total)
            ));
            body.push_str(&format!(
                "| 面试 | {} | {} |\n",
                overview.applications.interview,
                ratio(
                    overview.applications.interview,
                    overview.applications.screening
                )
            ));
            body.push_str(&format!(
                "| Offer | {} | {} |\n\n",
                overview.applications.offer,
                ratio(overview.applications.offer, overview.applications.interview)
            ));

            body.push_str("## 三、结论与建议\n\n");
            if overview.applications.total == 0 {
                body.push_str("- 投递链路尚无数据：职位已有供给，但学生无法完成投递，当前瓶颈在投递入口而不在岗位数量。\n");
                body.push_str(
                    "- 建议优先打通「简历 → 投递 → 状态流转」闭环，再评估就业质量指标。\n",
                );
            } else {
                body.push_str(&format!(
                    "- 投递转化：{} 次投递产生 {} 个 Offer。\n",
                    overview.applications.total, overview.applications.offer
                ));
            }
            body.push_str(&format!(
                "- 简历审核通过率 {}（{resume_approved}/{}），待审 {resume_pending} 份。\n",
                ratio(resume_approved, resume_approved + resume_revision),
                resume_approved + resume_revision
            ));
            body.push_str("- 建议将「职位类目」与「学生目标方向」做交叉统计，识别供给错配。\n");
        }
    }

    let summary = format!(
        "{}：账号 {} 个、在招职位 {} 个、简历 {} 份，数据取自业务表实时聚合。",
        scope_text, overview.users.total, overview.jobs.published, resume_total
    );
    (summary, body)
}

/// 读取嵌套数值字段（缺失按 0 处理）。
fn get_i64(value: &serde_json::Value, path: &[&str]) -> i64 {
    let mut cursor = value;
    for key in path {
        match cursor.get(*key) {
            Some(next) => cursor = next,
            None => return 0,
        }
    }
    cursor.as_i64().unwrap_or(0)
}

/// 百分比文案；分母为 0 时显示 `—`，避免出现 `NaN` 或 `0.0%` 的误读。
fn ratio(part: i64, whole: i64) -> String {
    if whole <= 0 {
        return "—".to_string();
    }
    format!("{:.1}%", part as f64 * 100.0 / whole as f64)
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("报告状态冲突，请刷新后重试"),
        RepoError::NotFound => AppError::not_found("报告不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "report database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(kind: &str) -> ReportDraft {
        ReportDraft {
            title: "测试报告".into(),
            kind: kind.into(),
            scope: "platform".into(),
            scope_value: None,
        }
    }

    #[test]
    fn ratio_handles_zero_denominator() {
        assert_eq!(ratio(1, 0), "—");
        assert_eq!(ratio(1, 4), "25.0%");
    }

    #[test]
    fn employment_report_contains_real_numbers() {
        let metrics = json!({
            "overview": {
                "users": {"total": 3, "students": 1, "teachers": 1, "admins": 1, "active": 3},
                "jobs": {"total": 8, "published": 8, "draft": 0, "closed": 0},
                "knowledge": {"documents": 8, "chunks": 22, "pending_review": 1, "embedded_chunks": 0},
                "applications": {"total": 0, "submitted": 0, "screening": 0, "interview": 0, "offer": 0},
                "trend": [], "job_categories": [], "recent_documents": []
            },
            "resumes": {"total": 4, "pending": 2, "approved": 1, "needs_revision": 1, "draft": 0}
        });
        let (summary, content) = render(&draft("employment"), &metrics);
        assert!(content.contains("| 在招职位 | 8"));
        assert!(content.contains("投递链路尚无数据"));
        assert!(summary.contains("简历 4 份"));
    }

    #[test]
    fn ability_report_flags_pending_backlog() {
        let metrics = json!({
            "overview": {"job_categories": []},
            "resumes": {"total": 4, "pending": 2, "approved": 1, "needs_revision": 1, "draft": 0}
        });
        let (_, content) = render(&draft("ability"), &metrics);
        assert!(content.contains("待审积压 2 份"));
        assert!(content.contains("50.0%"));
    }

    #[test]
    fn missing_metrics_do_not_panic() {
        let metrics = json!({});
        let (_, content) = render(&draft("market"), &metrics);
        assert!(content.contains("当前无在招职位"));
    }
}

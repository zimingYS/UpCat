//! AI 分析报告用例编排。
//!
//! 生成策略（两种引擎，接口形状不变）：
//! 1. **rule（默认）**：读取大盘与简历的真实聚合指标，用确定性模板生成 Markdown。
//!    不依赖外部模型，接口秒级返回，数字全部来自业务表。
//! 2. **llm（可选）**：同一份 `metrics` 作为 prompt 的唯一数据来源，交给 AI 服务
//!    组织语言，结果写回同一条记录并把 `engine` 标记为 `llm`。
//!    未配置模型密钥、超时或输出异常时**自动降级 rule**，并在正文注明降级原因，
//!    绝不用模板冒充大模型产出。
//!
//! 隐私约束：`metrics` 只含聚合数字，不含学生姓名、联系方式等个人信息原文。

use std::sync::Arc;

use chrono::Utc;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::report::{
    CohortStats, ReportDraft, ReportFilter, ReportRecord, ReportRepo, ReportStats, ScopeOptions,
};
use crate::domain::resume::ResumeRepo;
use crate::domain::stats::{AdminOverview, StatsRepo};
use crate::domain::user::CurrentUser;
use crate::error::AppError;
use crate::infrastructure::ai_service::AiServiceClient;

pub struct ReportService {
    reports: Arc<dyn ReportRepo>,
    stats: Arc<dyn StatsRepo>,
    resumes: Arc<dyn ResumeRepo>,
    /// llm 引擎的模型客户端（与升学规划 / 简历诊断共用同一实例）。
    ai: Arc<AiServiceClient>,
}

impl ReportService {
    pub fn new(
        reports: Arc<dyn ReportRepo>,
        stats: Arc<dyn StatsRepo>,
        resumes: Arc<dyn ResumeRepo>,
        ai: Arc<AiServiceClient>,
    ) -> Self {
        Self {
            reports,
            stats,
            resumes,
            ai,
        }
    }

    /// 报告可见范围：admin 全量；teacher 只看自己生成的报告；学生禁止。
    fn scope_filter(
        &self,
        actor: &CurrentUser,
        mut filter: ReportFilter,
    ) -> Result<ReportFilter, AppError> {
        require_actor(actor)?;
        if !actor.is_admin() {
            filter.generated_by = Some(actor.user_id);
        }
        Ok(filter)
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: ReportFilter,
    ) -> Result<(Vec<ReportRecord>, i64), AppError> {
        let filter = self.scope_filter(actor, filter)?;
        let items = self.reports.list(&filter).await.map_err(map_repo_error)?;
        let total = self.reports.count(&filter).await.map_err(map_repo_error)?;
        Ok((items, total))
    }

    pub async fn get(&self, actor: &CurrentUser, id: Uuid) -> Result<ReportRecord, AppError> {
        require_actor(actor)?;
        let record = self
            .reports
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("报告不存在"))?;
        ensure_readable(actor, &record)?;
        Ok(record)
    }

    pub async fn stats(&self, actor: &CurrentUser) -> Result<ReportStats, AppError> {
        require_actor(actor)?;
        let generated_by = (!actor.is_admin()).then_some(actor.user_id);
        self.reports
            .stats(generated_by)
            .await
            .map_err(map_repo_error)
    }

    /// 生成报告时可选的统计范围（年级 / 班级 / 专业 + 各口径学生数）。
    ///
    /// 教师只看自己名下学生的口径，管理端看全量并额外返回教师列表，
    /// 让「统计范围」从手填改为下拉选择，避免口径拼错、生成空报告。
    pub async fn scope_options(&self, actor: &CurrentUser) -> Result<ScopeOptions, AppError> {
        require_actor(actor)?;
        let advisor = (!actor.is_admin()).then_some(actor.user_id);
        self.reports
            .scope_options(advisor)
            .await
            .map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_actor(actor)?;
        let record = self
            .reports
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("报告不存在"))?;
        ensure_readable(actor, &record)?;
        self.reports.delete(id).await.map_err(map_repo_error)
    }

    /// 生成报告：先落 `running` 记录，再取数、生成、回写 `done`。
    ///
    /// 取数失败时把记录标成 `failed` 并返回错误，避免库里留下永久 `running` 的僵尸报告。
    /// 教师生成时口径自动收窄到本人指导的学生；admin 全量。
    pub async fn generate(
        &self,
        actor: &CurrentUser,
        draft: ReportDraft,
    ) -> Result<ReportRecord, AppError> {
        require_actor(actor)?;
        let draft = draft
            .normalize()
            .map_err(|msg| AppError::validation(msg.to_string()))?;
        let advisor = (!actor.is_admin()).then_some(actor.user_id);

        let id = self
            .reports
            .create(&draft, actor.user_id, None)
            .await
            .map_err(map_repo_error)?;

        let metrics = match self.collect_metrics(advisor, &draft).await {
            Ok(metrics) => metrics,
            Err(err) => {
                let _ = self.reports.fail(id, "聚合取数失败").await;
                return Err(err);
            }
        };

        // llm 引擎失败时降级 rule，并在正文首行注明，避免把模板报告冒充模型产出。
        let (summary, content, engine) = match self.llm_render(&draft, &metrics).await {
            Some(pair) => (pair.0, pair.1, "llm"),
            None => {
                let (summary, body) = render(&draft, &metrics);
                let body = if draft.engine.as_deref() == Some("llm") {
                    format!(
                        "> 注：模型服务不可用，本次已自动降级为聚合模板（rule）引擎，数字口径不变。\n\n{body}"
                    )
                } else {
                    body
                };
                (summary, body, "rule")
            }
        };
        if let Err(err) = self
            .reports
            .finish(id, engine, &summary, &content, &metrics)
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

    /// llm 引擎：同一份聚合指标交给 AI 服务组织语言。
    ///
    /// 任何失败（未配置密钥 / 超时 / 输出异常）都返回 `None`，由 `generate` 降级为
    /// 确定性模板；调用方据此把 `engine` 写成实际使用的引擎，不虚报。
    async fn llm_render(&self, draft: &ReportDraft, metrics: &Value) -> Option<(String, String)> {
        if draft.engine.as_deref() != Some("llm") {
            return None;
        }
        let payload = json!({
            "title": &draft.title,
            "kind": &draft.kind,
            "scope": &draft.scope,
            "scope_value": draft.scope_value.as_deref(),
            "metrics": metrics,
        });
        let result = match self.ai.generate_report(&payload).await {
            Ok(value) => value,
            Err(err) => {
                tracing::warn!(error = %err, "llm report generation failed, fallback to rule");
                return None;
            }
        };
        let content = result
            .get("content")
            .and_then(Value::as_str)?
            .trim()
            .to_string();
        if content.is_empty() {
            return None;
        }
        let summary = result
            .get("summary")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| render(draft, metrics).0);
        Some((summary, content))
    }

    /// 取数：大盘聚合 + 简历统计 + 口径内学生群像。只取聚合值，不取任何个人信息。
    async fn collect_metrics(
        &self,
        advisor: Option<Uuid>,
        draft: &ReportDraft,
    ) -> Result<serde_json::Value, AppError> {
        let overview = self.stats.overview().await.map_err(map_repo_error)?;
        let resumes = self.resumes.stats().await.map_err(map_repo_error)?;
        let cohort = self
            .reports
            .cohort(&draft.scope, draft.scope_value.as_deref(), advisor)
            .await
            .map_err(map_repo_error)?;
        Ok(json!({
            "overview": overview,
            "resumes": {
                "total": resumes.total,
                "pending": resumes.pending,
                "approved": resumes.approved,
                "needs_revision": resumes.needs_revision,
                "draft": resumes.draft,
            },
            "cohort": cohort,
        }))
    }
}

fn require_actor(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() || actor.is_teacher() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "report operation denied");
        Err(AppError::forbidden("仅教师与管理员可生成与查看分析报告"))
    }
}

/// 读取 / 删除权限：admin 全量；teacher 只能读自己生成的报告。
fn ensure_readable(actor: &CurrentUser, record: &ReportRecord) -> Result<(), AppError> {
    if actor.is_admin() {
        return Ok(());
    }
    if record.generated_by == Some(actor.user_id) {
        return Ok(());
    }
    tracing::warn!(user_id = %actor.user_id, report_id = %record.id, "report read denied");
    Err(AppError::forbidden("只能查看自己生成的报告"))
}

// ---- 模板生成 ----

/// 按设计稿的四章结构渲染 Markdown：样本与统计口径 / 当前进展 / 观察与解释 / 分组行动。
/// 全部数字来自 metrics 快照（业务表实时聚合），规则引擎只负责组织语言。
fn render(draft: &ReportDraft, metrics: &serde_json::Value) -> (String, String) {
    let overview: AdminOverview = serde_json::from_value(
        metrics
            .get("overview")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    )
    .unwrap_or_default();
    let resume_pending = get_i64(metrics, &["resumes", "pending"]);
    let resume_approved = get_i64(metrics, &["resumes", "approved"]);
    let cohort: CohortStats = serde_json::from_value(
        metrics
            .get("cohort")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    )
    .unwrap_or_default();

    let scope_text = match draft.scope.as_str() {
        "platform" => "全平台".to_string(),
        "grade" => format!("{} 届", draft.scope_value.clone().unwrap_or_default()),
        "class" => format!("{} 班", draft.scope_value.clone().unwrap_or_default()),
        "major" => format!("{} 专业", draft.scope_value.clone().unwrap_or_default()),
        _ => "全平台".to_string(),
    };

    let mut body = String::new();
    // 标题由页面详情头承载，正文不再重复输出 H1
    body.push_str(&format!(
        "> 统计范围：{scope_text} ｜ 生成时间：{} ｜ 引擎：聚合模板（rule）\n\n",
        Utc::now().format("%Y-%m-%d %H:%M")
    ));
    body.push_str("> 本报告所有数字均来自业务表实时聚合，不含任何学生个人信息。\n\n");

    // ---- 样本与统计口径 ----
    body.push_str("## 样本与统计口径\n\n");
    body.push_str(&format!(
        "统计范围：{scope_text}，共 {} 人。去向包括已登记与待确认记录，不能直接解释为最终毕业去向。\n\n",
        cohort.students
    ));
    if cohort.students == 0 {
        body.push_str("口径内暂无学生样本，以下分析仅反映平台整体运行状态，请先确认统计范围填写是否准确。\n\n");
    }

    // ---- 当前进展 ----
    body.push_str("## 当前进展\n\n");
    body.push_str("| 指标 | 数量 | 解释 |\n| --- | --- | --- |\n");
    body.push_str(&format!(
        "| 投递 | {} | 每份有效投递计一条，不代表不同学生数 |\n",
        cohort.applications
    ));
    body.push_str(&format!(
        "| Offer | {} | 包含待发放、已发放、接受与拒绝 |\n",
        cohort.offers
    ));
    body.push_str(&format!(
        "| 就业登记 | {} | 包含毕业前签约，需核实材料 |\n",
        cohort.employment
    ));
    body.push_str(&format!(
        "| 升学登记 | {} | 拟录取和调剂结果，按关联院校核对 |\n",
        cohort.further_study
    ));
    body.push_str(&format!(
        "| 已登记去向 | {} | 已确认的就业与升学登记合计 |\n",
        cohort.destinations
    ));
    body.push_str(&format!(
        "| 简历通过 | {} | 审核通过的简历份数，待审 {} 份 |\n\n",
        resume_approved, resume_pending
    ));

    // ---- 观察与解释 ----
    body.push_str("## 观察与解释\n\n");
    if cohort.students > 0 {
        let registered_ratio = ratio(cohort.destinations, cohort.students);
        body.push_str(&format!(
            "- 去向登记覆盖 {registered_ratio}（{}/{}），未登记学生是后续跟进的重点对象。\n",
            cohort.destinations, cohort.students
        ));
        if cohort.applications > 0 {
            body.push_str(&format!(
                "- 投递密度人均 {:.1} 次（{}/{}），投递集中在少数岗位时，应提醒学生把技能清单转换为可展示的项目证据。\n",
                cohort.applications as f64 / cohort.students as f64,
                cohort.applications, cohort.students
            ));
        } else {
            body.push_str("- 口径内尚无投递记录，应优先推送匹配职位并开放投递入口。\n");
        }
        if cohort.offers > 0 {
            body.push_str(&format!(
                "- 已有 {} 个 Offer 产生，可将获 Offer 学生的简历与面试路径整理为案例供同侪参考。\n",
                cohort.offers
            ));
        }
        if resume_pending > 0 {
            body.push_str(&format!(
                "- 简历侧待审 {resume_pending} 份，审核结论以站内通知实时触达学生，压积会拖慢投递节奏。\n"
            ));
        }
        match draft.kind.as_str() {
            "ability" => body.push_str("- 能力维度建议结合技能标签与测评结果交叉解读，避免单一看简历结论。\n"),
            "market" => body.push_str(&format!(
                "- 市场侧在招职位 {} 个，覆盖 {} 个类目，供给结构决定学生投递的上限空间。\n",
                overview.jobs.published,
                overview.job_categories.len()
            )),
            _ => body.push_str("- 技术与数据岗位的投递较集中，对低年级学生应优先关注课程基础、实践体验与方向探索，避免用尚未毕业的样本直接比较最终去向。\n"),
        }
    } else {
        body.push_str("- 当前无口径内学生样本，建议先补全学生学籍档案（年级 / 班级 / 专业），再重新生成报告。\n");
    }
    body.push('\n');

    // ---- 分组行动 ----
    body.push_str("## 分组行动\n\n");
    body.push_str("1. **未登记去向的学生**：逐一核对去向状态，两周内完成首次谈话与登记补录。\n");
    if cohort.applications > 0 {
        body.push_str(&format!(
            "2. **活跃投递学生（共 {} 次投递）**：检查简历质量与目标岗位的匹配缺口，定向补投。\n",
            cohort.applications
        ));
    } else {
        body.push_str("2. **零投递学生**：推送匹配职位清单，先完成一次完整投递动线体验。\n");
    }
    if resume_pending > 0 {
        body.push_str(&format!(
            "3. **简历待审（{resume_pending} 份）**：设定三个工作日内出审核结论的时限，退回必须附具体修改意见。\n"
        ));
    } else {
        body.push_str("3. **简历池维护**：组织一次集中互评，把已通过简历沉淀为可复用模板。\n");
    }
    body.push_str(&format!(
        "4. **数据口径维护**：本月内复核 {scope_text} 的学籍信息与去向登记材料，保证下一期报告口径一致。\n"
    ));

    let summary = format!(
        "{scope_text}：覆盖学生 {} 人，已登记去向 {}，投递 {} 次、Offer {} 个，数据取自业务表实时聚合。",
        cohort.students, cohort.destinations, cohort.applications, cohort.offers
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
            engine: None,
        }
    }

    #[test]
    fn ratio_handles_zero_denominator() {
        assert_eq!(ratio(1, 0), "—");
        assert_eq!(ratio(1, 4), "25.0%");
    }

    fn cohort_json() -> serde_json::Value {
        serde_json::json!({
            "students": 9, "destinations": 3, "employment": 2,
            "further_study": 1, "applications": 46, "offers": 6
        })
    }

    #[test]
    fn employment_report_contains_real_numbers() {
        let metrics = json!({
            "overview": {
                "users": {"total": 3, "students": 1, "teachers": 1, "admins": 1, "active": 3},
                "jobs": {"total": 8, "published": 8, "draft": 0, "closed": 0},
                "knowledge": {"documents": 8, "chunks": 22, "pending_review": 1, "embedded_chunks": 0},
                "applications": {"total": 0, "submitted": 0, "screening": 0, "interview": 0, "offer": 0, "accepted": 0, "rejected": 0},
                "job_categories": [], "recent_documents": []
            },
            "resumes": {"total": 4, "pending": 2, "approved": 1, "needs_revision": 1, "draft": 0},
            "cohort": cohort_json()
        });
        let (summary, content) = render(&draft("employment"), &metrics);
        assert!(content.contains("| 投递 | 46 |"));
        assert!(content.contains("## 样本与统计口径"));
        assert!(content.contains("## 分组行动"));
        assert!(summary.contains("覆盖学生 9 人"));
        assert!(summary.contains("Offer 6 个"));
    }

    #[test]
    fn ability_report_flags_pending_backlog() {
        let metrics = json!({
            "overview": {"job_categories": []},
            "resumes": {"total": 4, "pending": 2, "approved": 1, "needs_revision": 1, "draft": 0},
            "cohort": cohort_json()
        });
        let (_, content) = render(&draft("ability"), &metrics);
        assert!(content.contains("简历侧待审 2 份"));
        assert!(content.contains("33.3%"));
    }

    #[test]
    fn missing_metrics_do_not_panic() {
        let (_, content) = render(&draft("market"), &json!({}));
        assert!(content.contains("暂无学生样本"));
        assert!(content.contains("当前无口径内学生样本"));
    }
}

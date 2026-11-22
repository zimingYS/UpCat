//! 升学规划用例：目标管理、AI 规划生成、备考打卡。

use std::sync::Arc;

use chrono::NaiveDate;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::domain::plan::{
    NewTarget, PlanBaseline, PlanCheckin, PlanRepo, StudyPlan, StudyTarget, TARGET_KINDS,
    TARGET_STATUSES,
};
use crate::error::AppError;
use crate::infrastructure::ai_service::AiServiceClient;

pub struct PlanService {
    repo: Arc<dyn PlanRepo>,
    ai: Arc<AiServiceClient>,
}

impl PlanService {
    pub fn new(repo: Arc<dyn PlanRepo>, ai: Arc<AiServiceClient>) -> Self {
        Self { repo, ai }
    }

    pub async fn targets(&self, student_id: Uuid) -> Result<Vec<StudyTarget>, AppError> {
        self.repo.list_targets(student_id).await.map_err(map_repo)
    }

    pub async fn add_target(
        &self,
        student_id: Uuid,
        kind: &str,
        institution_id: Option<Uuid>,
        major_id: Option<Uuid>,
        note: Option<&str>,
    ) -> Result<StudyTarget, AppError> {
        let kind = kind.trim();
        if !TARGET_KINDS.contains(&kind) {
            return Err(AppError::validation("目标类型不合法"));
        }
        if let Some(note) = note
            && note.chars().count() > 200
        {
            return Err(AppError::validation("备注不能超过 200 字"));
        }
        let input = NewTarget {
            kind: kind.to_string(),
            institution_id,
            major_id,
            note: note.map(str::to_string),
        };
        match self.repo.create_target(student_id, &input).await {
            Ok(target) => Ok(target),
            Err(crate::domain::ports::RepoError::Conflict) => Err(
                AppError::business_rule_violation("已存在相同的目标，请直接更新它"),
            ),
            Err(err) => Err(map_repo(err)),
        }
    }

    pub async fn update_target(
        &self,
        student_id: Uuid,
        id: Uuid,
        status: Option<&str>,
        note: Option<&str>,
    ) -> Result<StudyTarget, AppError> {
        if let Some(status) = status {
            let status = status.trim();
            if !TARGET_STATUSES.contains(&status) {
                return Err(AppError::validation("目标状态不合法"));
            }
        }
        if let Some(note) = note
            && note.chars().count() > 200
        {
            return Err(AppError::validation("备注不能超过 200 字"));
        }
        self.repo
            .update_target(student_id, id, status, note)
            .await
            .map_err(map_repo)
    }

    pub async fn delete_target(&self, student_id: Uuid, id: Uuid) -> Result<(), AppError> {
        self.repo
            .delete_target(student_id, id)
            .await
            .map_err(map_repo)
    }

    /// 当前规划 + 最近打卡（一次拉齐，供 `/plan/current`）。
    pub async fn current(
        &self,
        student_id: Uuid,
        days: i32,
    ) -> Result<(Option<StudyPlan>, Vec<PlanCheckin>), AppError> {
        let plan = self.repo.current_plan(student_id).await.map_err(map_repo)?;
        let checkins = self
            .repo
            .list_checkins(student_id, days.clamp(1, 120))
            .await
            .map_err(map_repo)?;
        Ok((plan, checkins))
    }

    /// 学生水平基准（冲/稳/保分层的比较尺）。
    ///
    /// 优先级：手填位次 > 按分数插值。分数取手填分数，否则取最近一次模考打卡。
    pub async fn baseline(&self, student_id: Uuid) -> Result<PlanBaseline, AppError> {
        let (manual_score, manual_rank) = self.repo.baseline(student_id).await.map_err(map_repo)?;
        let mock = self.repo.latest_mock(student_id).await.map_err(map_repo)?;

        let (score, score_source, score_date) = match (manual_score, mock) {
            (Some(s), _) => (Some(s), "manual", None),
            (None, Some((date, s))) => (Some(s.round() as i32), "mock", Some(date)),
            (None, None) => (None, "none", None),
        };
        let Some(score) = score else {
            return Ok(PlanBaseline::empty());
        };
        if let Some(rank) = manual_rank {
            return Ok(PlanBaseline {
                rank: Some(rank),
                rank_source: "manual".to_string(),
                score: Some(score),
                score_source: score_source.to_string(),
                score_date,
                sample_size: 0,
            });
        }

        let curve = self.repo.score_rank_curve().await.map_err(map_repo)?;
        let estimated = estimate_rank(&curve, score);
        Ok(PlanBaseline {
            rank_source: if estimated.is_some() {
                "estimated"
            } else {
                "none"
            }
            .to_string(),
            rank: estimated,
            score: Some(score),
            score_source: score_source.to_string(),
            score_date,
            sample_size: curve.len() as i64,
        })
    }

    /// 更新手填基准（分数 / 位次都可空，两者皆空等于清除）。
    pub async fn update_baseline(
        &self,
        student_id: Uuid,
        score: Option<i32>,
        rank: Option<i32>,
    ) -> Result<PlanBaseline, AppError> {
        if let Some(score) = score
            && !(0..=500).contains(&score)
        {
            return Err(AppError::validation("基准分数需在 0-500 之间"));
        }
        if let Some(rank) = rank
            && !(1..=1_000_000).contains(&rank)
        {
            return Err(AppError::validation("基准位次取值不合法"));
        }
        self.repo
            .set_baseline(student_id, score, rank)
            .await
            .map_err(map_repo)?;
        self.baseline(student_id).await
    }

    /// AI 生成规划：拼学生画像与目标 → ai-service → 落库新版本。
    pub async fn generate(
        &self,
        student_id: Uuid,
        target_id: Option<Uuid>,
        brief: &StudentBrief,
    ) -> Result<StudyPlan, AppError> {
        if !self.ai.configured() {
            return Err(AppError::service_unavailable("AI 引擎未接入，无法生成规划"));
        }
        let targets = self.targets(student_id).await?;
        if targets.is_empty() {
            return Err(AppError::business_rule_violation(
                "请先添加至少一个升学/求职目标，再生成规划",
            ));
        }
        let focus = match target_id {
            Some(id) => match targets.iter().find(|t| t.id == id) {
                Some(t) => Some(json!({
                    "kind": t.kind,
                    "school": t.institution_name,
                    "major": t.major_name,
                    "status": t.status,
                    "note": t.note,
                })),
                None => {
                    return Err(AppError::not_found("目标不存在或不属于当前用户"));
                }
            },
            None => None,
        };

        let payload = json!({
            "student": {
                "name": brief.display_name,
                "major": brief.major,
                "grade": brief.grade,
                "college": brief.college,
            },
            "focus": focus,
            "targets": targets.iter().map(|t| json!({
                "kind": t.kind,
                "school": t.institution_name,
                "major": t.major_name,
                "status": t.status,
            })).collect::<Vec<_>>(),
        });

        let data = self
            .ai
            .generate_plan(&payload)
            .await
            .map_err(|err| AppError::service_unavailable(format!("AI 生成失败：{err}")))?;

        let title = data
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| "升学备考规划".to_string());
        let content = data.get("content").cloned().unwrap_or_else(|| data.clone());
        self.repo
            .save_plan(student_id, target_id, &title, &content, "ai")
            .await
            .map_err(map_repo)
    }

    /// 打卡（无规划时自动建一份手动计划）。
    pub async fn checkin(
        &self,
        student_id: Uuid,
        log_date: NaiveDate,
        task_key: &str,
        minutes: i32,
        mock_score: Option<f64>,
        note: Option<&str>,
    ) -> Result<PlanCheckin, AppError> {
        let task_key = task_key.trim();
        if task_key.is_empty() || task_key.chars().count() > 64 {
            return Err(AppError::validation("任务标识长度需为 1-64 字"));
        }
        if !(0..=24 * 60).contains(&minutes) {
            return Err(AppError::validation("学习时长取值不合法"));
        }
        if let Some(score) = mock_score
            && !(0.0..=500.0).contains(&score)
        {
            return Err(AppError::validation("模考分数取值不合法"));
        }
        if let Some(note) = note
            && note.chars().count() > 200
        {
            return Err(AppError::validation("备注不能超过 200 字"));
        }
        let plan = self
            .repo
            .ensure_current_plan(student_id)
            .await
            .map_err(map_repo)?;
        self.repo
            .upsert_checkin(
                student_id, plan.id, log_date, task_key, minutes, mock_score, note,
            )
            .await
            .map_err(map_repo)
    }

    pub async fn checkins(
        &self,
        student_id: Uuid,
        days: i32,
    ) -> Result<Vec<PlanCheckin>, AppError> {
        self.repo
            .list_checkins(student_id, days.clamp(1, 120))
            .await
            .map_err(map_repo)
    }
}

/// 生成规划时的学生画像（来自 `AuthContext`）。
#[derive(Debug, Clone, Default)]
pub struct StudentBrief {
    pub display_name: Option<String>,
    pub college: Option<String>,
    pub major: Option<String>,
    pub grade: Option<String>,
}

/// 由「分数 → 位次」样本曲线插值估算位次。
///
/// 输入 `curve` 按分数降序（调用方由 SQL 保证），返回按分数线性插值的位次；
/// 超出曲线两端时钳制到端点。同时把位次序列修正为随分数下降单调不减——
/// 单年样本里「398 分位次 24 / 400 分位次 47」这类抖动会让插值算出反直觉结果。
fn estimate_rank(curve: &[(i32, i32)], score: i32) -> Option<i32> {
    let mut points: Vec<(i32, i32)> = curve
        .iter()
        .map(|&(score, rank)| (score, rank))
        .filter(|&(s, r)| s > 0 && r > 0)
        .collect();
    if points.is_empty() {
        return None;
    }
    // 单调修正：分数低的位次不可能优于分数高的。
    for i in 1..points.len() {
        if points[i].1 < points[i - 1].1 {
            points[i].1 = points[i - 1].1;
        }
    }
    let first = points[0];
    let last = points[points.len() - 1];
    if score >= first.0 {
        return Some(first.1);
    }
    if score <= last.0 {
        return Some(last.1);
    }
    for pair in points.windows(2) {
        let (hi_score, hi_rank) = pair[0];
        let (lo_score, lo_rank) = pair[1];
        if score <= hi_score && score >= lo_score {
            if hi_score == lo_score {
                return Some(hi_rank);
            }
            let ratio = f64::from(hi_score - score) / f64::from(hi_score - lo_score);
            let rank = f64::from(hi_rank) + ratio * f64::from(lo_rank - hi_rank);
            return Some(rank.round() as i32);
        }
    }
    Some(last.1)
}

fn map_repo(err: crate::domain::ports::RepoError) -> AppError {
    match err {
        crate::domain::ports::RepoError::Unavailable => {
            AppError::service_unavailable("数据库不可用")
        }
        crate::domain::ports::RepoError::Conflict => {
            AppError::business_rule_violation("记录冲突，请刷新后重试")
        }
        crate::domain::ports::RepoError::NotFound => AppError::not_found("资源不存在"),
        crate::domain::ports::RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::estimate_rank;

    /// 由真实库（2025 年样本）抽出的曲线片段，按分数降序。
    const CURVE: &[(i32, i32)] = &[
        (400, 47),
        (398, 24),
        (395, 47),
        (385, 42),
        (380, 113),
        (370, 213),
        (362, 588),
        (355, 1128),
        (345, 1692),
        (332, 3196),
        (330, 4512),
        (320, 7144),
        (312, 9212),
        (295, 22560),
        (290, 30080),
    ];

    #[test]
    fn empty_curve_yields_none() {
        assert_eq!(estimate_rank(&[], 350), None);
    }

    #[test]
    fn clamps_beyond_both_ends() {
        assert_eq!(estimate_rank(CURVE, 450), Some(47));
        assert_eq!(estimate_rank(CURVE, 200), Some(30080));
    }

    #[test]
    fn exact_point_returns_its_rank() {
        assert_eq!(estimate_rank(CURVE, 355), Some(1128));
        assert_eq!(estimate_rank(CURVE, 330), Some(4512));
    }

    #[test]
    fn interpolates_between_neighbours() {
        // 345(1692) 与 332(3196) 之间：338 居中 → 约 2444
        let rank = estimate_rank(CURVE, 338).unwrap();
        assert!((2300..=2600).contains(&rank), "插值结果 {rank} 越界");
    }

    #[test]
    fn enforces_monotonic_ranks() {
        // 398 的位次优于 400（样本抖动），修正后 398 不应优于 400。
        let rank_at_398 = estimate_rank(CURVE, 398).unwrap();
        let rank_at_400 = estimate_rank(CURVE, 400).unwrap();
        assert!(
            rank_at_398 >= rank_at_400,
            "分数更低却位次更优：{rank_at_398} < {rank_at_400}"
        );
    }

    #[test]
    fn single_point_curve_is_flat() {
        assert_eq!(estimate_rank(&[(350, 5000)], 350), Some(5000));
        assert_eq!(estimate_rank(&[(350, 5000)], 200), Some(5000));
        assert_eq!(estimate_rank(&[(350, 5000)], 400), Some(5000));
    }
}

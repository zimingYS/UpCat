//! 升学规划用例：目标管理、AI 规划生成、备考打卡。

use std::sync::Arc;

use chrono::NaiveDate;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::domain::plan::{
    NewTarget, PlanCheckin, PlanRepo, StudyPlan, StudyTarget, TARGET_KINDS, TARGET_STATUSES,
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
        if let Some(note) = note {
            if note.chars().count() > 200 {
                return Err(AppError::validation("备注不能超过 200 字"));
            }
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
        if let Some(note) = note {
            if note.chars().count() > 200 {
                return Err(AppError::validation("备注不能超过 200 字"));
            }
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
        if minutes < 0 || minutes > 24 * 60 {
            return Err(AppError::validation("学习时长取值不合法"));
        }
        if let Some(score) = mock_score {
            if !(0.0..=500.0).contains(&score) {
                return Err(AppError::validation("模考分数取值不合法"));
            }
        }
        if let Some(note) = note {
            if note.chars().count() > 200 {
                return Err(AppError::validation("备注不能超过 200 字"));
            }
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

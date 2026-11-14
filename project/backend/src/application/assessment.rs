//! 霍兰德测评用例：校验作答 → 计算六维分数与兴趣代码 → 只追加落库。
//!
//! 服务端不信任客户端传来的 `code`：一律按分数降序取前三维度重新计算，
//! 避免前端伪造画像；`answers` 原样保留以便后续复盘题目与重测对比。

use std::sync::Arc;

use serde_json::Value;

use crate::domain::assessment::{HollandRepo, HollandResult, NewHollandResult, HOLLAND_DIMENSIONS};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 原始作答 JSON 的序列化长度上限，防止往库里塞大对象。
const MAX_ANSWERS_CHARS: usize = 20_000;
/// 单维分数上限（前端每维 0~4 分 × 20）。
const MAX_DIMENSION_SCORE: f64 = 100.0;

pub struct AssessmentService {
    repo: Arc<dyn HollandRepo>,
    /// AI 服务客户端：生成测评的深度解读，未配置时返回可读错误由前端降级。
    ai: Arc<crate::infrastructure::ai_service::AiServiceClient>,
}

impl AssessmentService {
    pub fn new(
        repo: Arc<dyn HollandRepo>,
        ai: Arc<crate::infrastructure::ai_service::AiServiceClient>,
    ) -> Self {
        Self { repo, ai }
    }

    /// 最近一次测评；未测评返回 None（前端渲染空态）。
    pub async fn latest(
        &self,
        actor: &CurrentUser,
    ) -> Result<Option<HollandResult>, AppError> {
        require_student(actor)?;
        self.repo
            .latest(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 提交一次测评：校验 → 计算代码 → 追加写入。
    pub async fn submit(
        &self,
        actor: &CurrentUser,
        answers: Value,
        scores: Value,
    ) -> Result<HollandResult, AppError> {
        require_student(actor)?;

        if !answers.is_object() || answers.as_object().is_none_or(|m| m.is_empty()) {
            return Err(AppError::validation("作答内容不能为空"));
        }
        if answers.to_string().chars().count() > MAX_ANSWERS_CHARS {
            return Err(AppError::validation("作答内容过长"));
        }
        let Some(score_map) = scores.as_object() else {
            return Err(AppError::validation("分数必须是 RIASEC 六维对象"));
        };
        if score_map.len() != HOLLAND_DIMENSIONS.len() {
            return Err(AppError::validation("必须提交完整的 RIASEC 六维分数"));
        }

        let mut ranked: Vec<(&str, f64)> = Vec::with_capacity(HOLLAND_DIMENSIONS.len());
        for dimension in HOLLAND_DIMENSIONS {
            let value = score_map
                .get(dimension)
                .and_then(Value::as_f64)
                .ok_or_else(|| AppError::validation(format!("维度 {dimension} 分数必须是数字")))?;
            if !(0.0..=MAX_DIMENSION_SCORE).contains(&value) {
                return Err(AppError::validation(format!(
                    "维度 {dimension} 分数必须在 0~{MAX_DIMENSION_SCORE} 之间"
                )));
            }
            ranked.push((dimension, value));
        }
        // sort_by 为稳定排序：同分时保持 RIASEC 固有顺序，结果可复现。
        ranked.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let code: String = ranked.iter().take(3).map(|(d, _)| *d).collect();

        self.repo
            .submit(
                actor.user_id,
                &NewHollandResult {
                    answers,
                    scores,
                    code,
                },
            )
            .await
            .map_err(map_repo_error)
    }

    /// 基于最近一次测评生成 AI 深度解读，并写回该条记录。
    ///
    /// 只读最近一次结果：分数与代码都由服务端此前算出，不接受前端覆盖。
    pub async fn generate_report(
        &self,
        actor: &CurrentUser,
    ) -> Result<HollandResult, AppError> {
        require_student(actor)?;

        let latest = self
            .repo
            .latest(actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::validation("请先完成测评，再生成深度解读"))?;

        let payload = serde_json::json!({
            "scores": latest.scores,
            "code": latest.code,
        });
        let report = self
            .ai
            .assessment_report(&payload)
            .await
            .map_err(AppError::service_unavailable)?;

        self.repo
            .save_ai_report(latest.id, actor.user_id, &report)
            .await
            .map_err(map_repo_error)?;

        Ok(HollandResult {
            ai_report: Some(report),
            ..latest
        })
    }
}

fn require_student(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_student() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "student assessment access denied");
        Err(AppError::forbidden("仅学生可查看与提交职业测评"))
    }
}

fn map_repo_error(err: crate::domain::ports::RepoError) -> AppError {
    match err {
        crate::domain::ports::RepoError::Unavailable => {
            AppError::service_unavailable("数据库不可用")
        }
        crate::domain::ports::RepoError::Conflict => {
            AppError::business_rule_violation("测评结果写入冲突，请重试")
        }
        crate::domain::ports::RepoError::NotFound => AppError::not_found("测评记录不存在"),
        crate::domain::ports::RepoError::Database(detail) => {
            tracing::error!(error = %detail, "holland database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn top_three_dimensions_form_the_code() {
        let mut ranked = vec![
            ("R", 20.0),
            ("I", 80.0),
            ("A", 40.0),
            ("S", 60.0),
            ("E", 0.0),
            ("C", 80.0),
        ];
        ranked.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let code: String = ranked.iter().take(3).map(|(d, _)| *d).collect();
        // I 与 C 同分，稳定排序保留 RIASEC 原顺序 → I 在前
        assert_eq!(code, "ICS");
        assert_eq!(json!({"R": 20})["R"].as_f64(), Some(20.0));
    }
}

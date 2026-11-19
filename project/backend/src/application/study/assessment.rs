//! 霍兰德测评用例：查量表 → 校验作答 → 服务端权威计分 → 只追加落库。
//!
//! 量表题目落库后（迁移 0049），作答键与计分都以 `holland_scale_items` 为
//! 单一事实源：服务端不信任客户端传来的分数与代码，一律按量表重算，
//! 避免前端伪造画像；`answers` 原样保留以便后续复盘题目与重测对比。

use std::sync::Arc;

use serde_json::Value;

use crate::domain::assessment::{
    HollandRepo, HollandResult, HollandScale, NewHollandResult, score_answers,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 原始作答 JSON 的序列化长度上限，防止往库里塞大对象。
const MAX_ANSWERS_CHARS: usize = 20_000;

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

    /// 量表全貌（元信息 + 24 题清单）；任何登录角色可读，供测评页展示「量表说明」。
    pub async fn scale(&self) -> Result<HollandScale, AppError> {
        let items = self.repo.scale_items().await.map_err(map_repo_error)?;
        let (name, version, basis, scoring_rule) = HollandScale::meta();
        Ok(HollandScale {
            name,
            version,
            basis,
            scoring_rule,
            items,
        })
    }

    /// 最近一次测评；未测评返回 None（前端渲染空态）。
    pub async fn latest(&self, actor: &CurrentUser) -> Result<Option<HollandResult>, AppError> {
        require_student(actor)?;
        self.repo
            .latest(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 提交一次测评：校验作答 → 服务端计分与算代码 → 追加写入。
    pub async fn submit(
        &self,
        actor: &CurrentUser,
        answers: Value,
    ) -> Result<HollandResult, AppError> {
        require_student(actor)?;

        if !answers.is_object() || answers.as_object().is_none_or(|m| m.is_empty()) {
            return Err(AppError::validation("作答内容不能为空"));
        }
        if answers.to_string().chars().count() > MAX_ANSWERS_CHARS {
            return Err(AppError::validation("作答内容过长"));
        }
        let answer_map = answers.as_object().expect("checked object above");

        let items = self.repo.scale_items().await.map_err(map_repo_error)?;
        let (scores, code) =
            score_answers(&items, answer_map).map_err(AppError::validation)?;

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
    pub async fn generate_report(&self, actor: &CurrentUser) -> Result<HollandResult, AppError> {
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

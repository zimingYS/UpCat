//! 提示词库用例编排（仅管理员）。
//!
//! 权限：读写都限管理员；AI 服务侧只读启用项，经内网接口下发。
//! 校验：标题/内容长度、分类枚举、slug 字符集，避免把一条坏规则推给全部对话。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::prompt::{
    NewPrompt, PROMPT_CATEGORIES, PromptPatch, PromptRepo, PromptTemplate, normalize_slug,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

const MAX_TITLE_LEN: usize = 60;
const MAX_CONTENT_LEN: usize = 8000;
const MAX_SLUG_LEN: usize = 40;

pub struct PromptService {
    repo: Arc<dyn PromptRepo>,
}

impl PromptService {
    pub fn new(repo: Arc<dyn PromptRepo>) -> Self {
        Self { repo }
    }

    /// 管理端列表（含停用项）。
    pub async fn list(&self, actor: &CurrentUser) -> Result<Vec<PromptTemplate>, AppError> {
        require_admin(actor)?;
        self.repo.list().await.map_err(map_repo_error)
    }

    /// 启用项：供内网接口下发给 AI 服务，不校验管理员（服务令牌已在前置做掉）。
    pub async fn enabled(&self) -> Result<Vec<PromptTemplate>, AppError> {
        self.repo.list_enabled().await.map_err(map_repo_error)
    }

    pub async fn create(
        &self,
        actor: &CurrentUser,
        cmd: NewPrompt,
    ) -> Result<PromptTemplate, AppError> {
        require_admin(actor)?;
        let title = require_text(&cmd.title, "标题", MAX_TITLE_LEN)?;
        let content = require_text(&cmd.content, "内容", MAX_CONTENT_LEN)?;
        let category = require_category(&cmd.category)?;

        // slug 允许手填（便于对齐 intent_xxx 这类约定），留空则由标题派生
        let raw_slug = if cmd.slug.trim().is_empty() {
            title.clone()
        } else {
            cmd.slug.clone()
        };
        let mut slug = normalize_slug(&raw_slug);
        if slug.is_empty() {
            // 纯中文标题归一化后为空：自动补一个可用标识，否则用户永远存不进去
            let suffix: String = Uuid::new_v4()
                .simple()
                .to_string()
                .chars()
                .take(8)
                .collect();
            slug = match category.as_str() {
                "intent" => format!("intent_{suffix}"),
                "base" => format!("base_{suffix}"),
                _ => format!("extra_{suffix}"),
            };
        }
        if slug.chars().count() > MAX_SLUG_LEN {
            return Err(AppError::validation(
                "标识不超过 40 个字符（仅字母、数字、下划线）",
            ));
        }
        if category == "intent" && !slug.starts_with("intent_") {
            return Err(AppError::validation(
                "领域提示的标识需以 intent_ 开头（如 intent_study）",
            ));
        }

        let cmd = NewPrompt {
            slug,
            title,
            category,
            content,
            enabled: cmd.enabled,
            sort_order: cmd.sort_order,
            updated_by: Some(actor.username.clone()),
        };
        self.repo.create(&cmd).await.map_err(map_repo_error)
    }

    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        patch: PromptPatch,
    ) -> Result<PromptTemplate, AppError> {
        require_admin(actor)?;
        let patch = PromptPatch {
            title: patch
                .title
                .as_deref()
                .map(|value| require_text(value, "标题", MAX_TITLE_LEN))
                .transpose()?,
            category: patch
                .category
                .as_deref()
                .map(require_category)
                .transpose()?,
            content: patch
                .content
                .as_deref()
                .map(|value| require_text(value, "内容", MAX_CONTENT_LEN))
                .transpose()?,
            enabled: patch.enabled,
            sort_order: patch.sort_order,
            updated_by: Some(actor.username.clone()),
        };
        self.repo.update(id, &patch).await.map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        // 基础规则是回答风格与引用规范的根：删掉会让「改措辞」变成「换人格」，
        // 允许停用（回落代码默认）但不允许删除。
        if let Some(record) = self.repo.find(id).await.map_err(map_repo_error)?
            && record.category == "base"
        {
            return Err(AppError::business_rule_violation(
                "基础规则不可删除，可改为停用（停用后回落到代码内置默认值）",
            ));
        }
        if !self.repo.delete(id).await.map_err(map_repo_error)? {
            return Err(AppError::not_found("提示词不存在"));
        }
        Ok(())
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "prompt operation denied");
        Err(AppError::forbidden("仅管理员可管理提示词库"))
    }
}

fn require_text(raw: &str, label: &str, max: usize) -> Result<String, AppError> {
    let value = raw.trim();
    if value.is_empty() {
        return Err(AppError::validation(format!("{label}不能为空")));
    }
    if value.chars().count() > max {
        return Err(AppError::validation(format!("{label}不能超过 {max} 字")));
    }
    Ok(value.to_string())
}

fn require_category(raw: &str) -> Result<String, AppError> {
    let value = raw.trim().to_ascii_lowercase();
    if PROMPT_CATEGORIES.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err(AppError::validation("分类只能是 base / intent / extra"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("提示词标识（slug）已存在"),
        RepoError::NotFound => AppError::not_found("提示词不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "prompt database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::require_category;

    #[test]
    fn category_is_case_insensitive_and_trimmed() {
        assert_eq!(require_category(" Base ").unwrap(), "base");
        assert!(require_category("prompt").is_err());
    }
}

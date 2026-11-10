//! 资讯文章用例编排：管理端 / 教师端写、学生端读。
//!
//! 权限：写操作仅管理员或教师（教师只能改自己创建的文章）；读列表允许管理员与教师
//! （含草稿 / 下架），学生端只展示 `published`（由 `published_only` 参数收窄）。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::article::{
    ARTICLE_STATUSES, ArticleFilter, ArticleInput, ArticleRecord, ArticleRepo, ArticleStats,
    MIN_CONTENT_CHARS,
};
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct ArticleService {
    repo: Arc<dyn ArticleRepo>,
}

impl ArticleService {
    pub fn new(repo: Arc<dyn ArticleRepo>) -> Self {
        Self { repo }
    }

    /// 文章列表。管理员可见全部状态；其他角色强制只看已发布。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        mut filter: ArticleFilter,
        published_only: bool,
    ) -> Result<(Vec<ArticleRecord>, i64), AppError> {
        if (!actor.is_admin() && !actor.is_teacher()) || published_only {
            filter.status = Some("published".to_string());
            // 非管理员 / 教师不允许按「草稿」筛选绕过可见性。
        }
        let items = self.repo.list(&filter).await.map_err(map_repo_error)?;
        let total = self.repo.count(&filter).await.map_err(map_repo_error)?;
        Ok((items, total))
    }

    /// 文章详情：非管理员只能看已发布。
    pub async fn get(&self, actor: &CurrentUser, id: Uuid) -> Result<ArticleRecord, AppError> {
        let article = self.repo.find(id).await.map_err(map_repo_error)?;
        match article {
            Some(a) if actor.is_admin() || actor.is_teacher() || a.status == "published" => Ok(a),
            Some(_) => Err(AppError::not_found("文章不存在")),
            None => Err(AppError::not_found("文章不存在")),
        }
    }

    /// 新建文章（默认草稿；`publish = true` 直接发布，仍走正文长度校验）。
    pub async fn create(
        &self,
        actor: &CurrentUser,
        input: ArticleInput,
        publish: bool,
    ) -> Result<Uuid, AppError> {
        require_admin_or_teacher(actor)?;
        let input = normalize(input)?;
        let status = if publish {
            ensure_publishable(&input)?;
            "published"
        } else {
            "draft"
        };
        self.repo
            .create(actor.user_id, &actor.username, &input, status)
            .await
            .map_err(map_repo_error)
    }

    /// 更新文章（不改变状态；发布走 `change_status`）。教师只能改自己创建的。
    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        input: ArticleInput,
    ) -> Result<(), AppError> {
        require_admin_or_teacher(actor)?;
        let input = normalize(input)?;
        let record = self
            .repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("文章不存在"))?;
        require_owner_or_admin(actor, record.author_id)?;
        // 已发布文章保存时必须仍然可发布，避免把正文删空后线上出现空文章。
        if record.status == "published" {
            ensure_publishable(&input)?;
        }
        self.repo.update(id, &input).await.map_err(map_repo_error)
    }

    /// 状态流转：`published` / `offline` / `draft`。教师只能改自己创建的。
    pub async fn change_status(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        status: &str,
    ) -> Result<(), AppError> {
        require_admin_or_teacher(actor)?;
        if !ARTICLE_STATUSES.contains(&status) {
            return Err(AppError::validation(
                "文章状态只允许 draft / published / offline",
            ));
        }
        let record = self
            .repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("文章不存在"))?;
        require_owner_or_admin(actor, record.author_id)?;
        if status == "published" {
            let input = ArticleInput {
                title: record.title.clone(),
                summary: record.summary.clone(),
                content: record.content.clone(),
                cover_url: record.cover_url.clone(),
                category: record.category.clone(),
            };
            ensure_publishable(&input)?;
        }
        self.repo
            .change_status(id, status)
            .await
            .map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin_or_teacher(actor)?;
        let record = self
            .repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("文章不存在"))?;
        require_owner_or_admin(actor, record.author_id)?;
        self.repo.delete(id).await.map_err(map_repo_error)
    }

    pub async fn stats(&self, actor: &CurrentUser) -> Result<ArticleStats, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo.stats().await.map_err(map_repo_error)
    }
}

fn require_admin_or_teacher(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() || actor.is_teacher() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "article operation denied");
        Err(AppError::forbidden("仅管理员或教师可管理资讯文章"))
    }
}

/// 写操作收窄：管理员全权，教师只能改自己创建的文章。
fn require_owner_or_admin(actor: &CurrentUser, author_id: Uuid) -> Result<(), AppError> {
    if actor.is_admin() || author_id == actor.user_id {
        Ok(())
    } else {
        Err(AppError::forbidden("只能编辑自己创建的文章"))
    }
}

/// 规范化字段：标题必备、摘要可自动截取、正文去首尾空白。
fn normalize(input: ArticleInput) -> Result<ArticleInput, AppError> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::validation("文章标题不能为空"));
    }
    if title.chars().count() > 120 {
        return Err(AppError::validation("文章标题不能超过 120 字"));
    }
    let content = input.content.trim().to_string();
    if content.is_empty() {
        return Err(AppError::validation("文章正文不能为空"));
    }
    let summary = {
        let raw = input.summary.trim().to_string();
        if raw.is_empty() {
            // 摘要留空时取正文前 60 字（去掉 Markdown 标记），列表页不至于大片空白。
            let plain: String = content
                .lines()
                .filter(|line| !line.trim_start().starts_with('#'))
                .collect::<Vec<_>>()
                .join(" ");
            plain.chars().take(60).collect()
        } else {
            raw
        }
    };
    if summary.chars().count() > 200 {
        return Err(AppError::validation("文章摘要不能超过 200 字"));
    }
    Ok(ArticleInput {
        title,
        summary,
        content,
        cover_url: input.cover_url.filter(|u| !u.trim().is_empty()),
        category: input
            .category
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty()),
    })
}

/// 发布前的最小正文要求：正文长度与标题不能是占位内容。
fn ensure_publishable(input: &ArticleInput) -> Result<(), AppError> {
    if input.content.chars().count() < MIN_CONTENT_CHARS {
        return Err(AppError::validation(format!(
            "正文至少 {MIN_CONTENT_CHARS} 字才能发布，请补充内容后再试"
        )));
    }
    Ok(())
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("文章数据冲突，请刷新后重试"),
        RepoError::NotFound => AppError::not_found("文章或分类不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "article database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(title: &str, content: &str) -> ArticleInput {
        ArticleInput {
            title: title.into(),
            summary: "  ".into(),
            content: content.into(),
            cover_url: Some("  ".into()),
            category: Some(" guide ".into()),
        }
    }

    #[test]
    fn normalize_derives_summary_from_content() {
        let normalized = normalize(input(
            " 秋招时间线 ",
            "# 标题\n九月开始投递，十月集中面试，十一月补录。",
        ))
        .expect("应通过");
        assert_eq!(normalized.title, "秋招时间线");
        assert_eq!(normalized.category.as_deref(), Some("guide"));
        assert_eq!(normalized.cover_url, None);
        assert!(normalized.summary.starts_with("九月开始投递"));
    }

    #[test]
    fn publish_rejects_short_content() {
        let normalized = normalize(input("短文", "太短了")).expect("草稿允许");
        assert!(ensure_publishable(&normalized).is_err());
    }

    #[test]
    fn empty_title_is_rejected() {
        assert!(normalize(input("   ", "正文内容足够长足够长足够长足够长")).is_err());
    }
}

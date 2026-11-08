//! 标签用例编排：三端读、管理端写。
//!
//! - 学生 / 教师：拉取启用中的标签做筛选；
//! - 管理员：标签增删改、给院校绑定标签。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::tag::{Tag, TagChip, TagRepo, UpsertTag};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct TagService {
    repo: Arc<dyn TagRepo>,
}

impl TagService {
    pub fn new(repo: Arc<dyn TagRepo>) -> Self {
        Self { repo }
    }

    /// 标签列表。非管理员只能看到启用中的标签。
    pub async fn list(&self, actor: &CurrentUser, include_disabled: bool) -> Result<Vec<Tag>, AppError> {
        let include = include_disabled && actor.is_admin();
        self.repo.list_tags(include).await.map_err(map_repo_error)
    }

    /// 管理员：新建标签。
    pub async fn create(&self, actor: &CurrentUser, cmd: UpsertTag) -> Result<Uuid, AppError> {
        require_admin(actor)?;
        let cmd = normalize(cmd)?;
        self.repo.create_tag(&cmd).await.map_err(map_repo_error)
    }

    /// 管理员：更新标签。
    pub async fn update(&self, actor: &CurrentUser, id: Uuid, cmd: UpsertTag) -> Result<(), AppError> {
        require_admin(actor)?;
        let cmd = normalize(cmd)?;
        self.repo.update_tag(id, &cmd).await.map_err(map_repo_error)
    }

    /// 管理员：删除标签。
    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        self.repo.delete_tag(id).await.map_err(map_repo_error)
    }

    /// 管理员：覆盖式设置院校标签集合。
    pub async fn set_institution_tags(
        &self,
        actor: &CurrentUser,
        institution_id: Uuid,
        tag_ids: &[Uuid],
    ) -> Result<(), AppError> {
        require_admin(actor)?;
        self.repo
            .set_institution_tags(institution_id, tag_ids)
            .await
            .map_err(map_repo_error)
    }

    /// 某院校当前标签（三端可读）。
    pub async fn of_institution(&self, institution_id: Uuid) -> Result<Vec<TagChip>, AppError> {
        self.repo
            .tags_of_institution(institution_id)
            .await
            .map_err(map_repo_error)
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "tag admin operation denied");
        Err(AppError::forbidden("仅管理员可执行该操作"))
    }
}

/// 规范化并校验标签字段：名称非空、slug 只允许小写字母/数字/连字符。
fn normalize(cmd: UpsertTag) -> Result<UpsertTag, AppError> {
    let name = cmd.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("标签名称不能为空"));
    }
    let slug = cmd.slug.trim().to_lowercase();
    if slug.is_empty() {
        return Err(AppError::validation("标签标识（slug）不能为空"));
    }
    if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(AppError::validation("标签标识只允许小写字母、数字、连字符"));
    }
    let color = cmd.color.trim().to_string();
    let color = if color.is_empty() {
        "#409EFF".to_string()
    } else {
        color
    };
    Ok(UpsertTag {
        name,
        slug,
        color,
        sort: cmd.sort,
        enabled: cmd.enabled,
        remark: cmd.remark.filter(|r| !r.trim().is_empty()),
    })
}

fn map_repo_error(err: crate::domain::ports::RepoError) -> AppError {
    match err {
        crate::domain::ports::RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        crate::domain::ports::RepoError::Conflict => AppError::validation("标签标识已存在"),
        crate::domain::ports::RepoError::NotFound => AppError::not_found("标签不存在"),
        crate::domain::ports::RepoError::Database(detail) => {
            tracing::error!(error = %detail, "tag database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

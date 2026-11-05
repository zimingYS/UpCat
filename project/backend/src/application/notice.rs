//! 通知公告用例编排：列表、详情、发布者、标记已读。
//!
//! 分层职责：本层只做取数、**学校隔离**与错误映射；不实现 HTTP 细节。
//! 隔离恒以 `actor.school_id` 为硬边界，`None` 时列表/发布者返回空、详情/标记返回 404，
//! 避免无谓查询与跨校泄露。`is_read` 关联 `actor.user_id`。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::notice::{NoticeFilter, NoticeItem, NoticeRepo, PublisherOption};
use crate::domain::ports::RepoError;
use crate::domain::repair::{Page, PageResult};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 通知公告服务（用例编排）。
pub struct NoticeService {
    notices: Arc<dyn NoticeRepo>,
}

impl NoticeService {
    pub fn new(notices: Arc<dyn NoticeRepo>) -> Self {
        Self { notices }
    }

    /// 通知列表；`school_id` 缺失时返回空（不查库）。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: NoticeFilter,
        page: Page,
    ) -> Result<PageResult<NoticeItem>, AppError> {
        let school_id = match actor.school_id {
            Some(sid) => sid,
            None => return Ok(PageResult { items: vec![], total: 0 }),
        };
        self.notices
            .list(actor.user_id, school_id, &filter, page)
            .await
            .map_err(map_repo_error)
    }

    /// 通知详情；`school_id` 缺失或通知不存在/不归属本校 → 404。
    pub async fn get(
        &self,
        id: Uuid,
        actor: &CurrentUser,
    ) -> Result<NoticeItem, AppError> {
        let school_id = match actor.school_id {
            Some(sid) => sid,
            None => return Err(AppError::not_found("通知不存在")),
        };
        self.notices
            .find(id, actor.user_id, school_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("通知不存在"))
    }

    /// 发布者列表；`school_id` 缺失时返回空（不查库）。
    pub async fn list_publishers(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<PublisherOption>, AppError> {
        let school_id = match actor.school_id {
            Some(sid) => sid,
            None => return Ok(vec![]),
        };
        self.notices
            .list_publishers(school_id)
            .await
            .map_err(map_repo_error)
    }

    /// 幂等标记已读：先校验通知存在且属于本校（避免对不可见通知写读记录），再写入。
    pub async fn mark_read(
        &self,
        id: Uuid,
        actor: &CurrentUser,
    ) -> Result<(), AppError> {
        let school_id = match actor.school_id {
            Some(sid) => sid,
            None => return Err(AppError::not_found("通知不存在")),
        };
        self.notices
            .find(id, actor.user_id, school_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("通知不存在"))?;
        self.notices
            .mark_read(id, actor.user_id)
            .await
            .map_err(map_repo_error)
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 只读/幂等写不期望唯一冲突，出现即视为内部异常（不泄露细节）。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "notice repo failed");
            AppError::internal("服务内部错误")
        }
    }
}
//! 院校专业库用例编排：三端共用查询，写操作仅 admin。
//!
//! - 学生：列表（带收藏状态）、详情、收藏 toggle、收藏列表；
//! - 教师：列表、详情（推荐学生时参考）；
//! - 管理员：院校/专业的增删改、分数线查询。

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::institution::{
    ADMISSION_EXAM_TYPES, AdmissionRecord, InstitutionAdminStats, InstitutionDetail,
    InstitutionFilter, InstitutionRepo, InstitutionSummary, MajorSummary, NewAdmission, SchoolHit,
    UpsertInstitution, UpsertMajor,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct InstitutionService {
    repo: Arc<dyn InstitutionRepo>,
}

impl InstitutionService {
    pub fn new(repo: Arc<dyn InstitutionRepo>) -> Self {
        Self { repo }
    }

    /// 院校列表（任何已登录用户）。`viewer_id` 用于携带该用户的收藏状态。
    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: InstitutionFilter,
    ) -> Result<(Vec<InstitutionSummary>, i64), AppError> {
        self.repo
            .list_institutions(&filter, Some(actor.user_id))
            .await
            .map_err(map_repo_error)
    }

    /// AI 内网检索（`/internal/tools/schools` 回调）：**不做角色校验**，
    /// 调用方必须是带内网令牌的路由；返回面向提示词装配的精简命中。
    pub async fn search_internal(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SchoolHit>, AppError> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        self.repo
            .search_for_ai(query, limit.clamp(1, 10) as i64)
            .await
            .map_err(map_repo_error)
    }

    /// 院校详情（含专业与最近位次摘要）。
    pub async fn detail(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<InstitutionDetail, AppError> {
        self.repo
            .get_institution(id, Some(actor.user_id))
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("院校不存在"))
    }

    /// 某专业历年录取数据。
    pub async fn admissions(
        &self,
        _actor: &CurrentUser,
        major_id: Uuid,
    ) -> Result<Vec<AdmissionRecord>, AppError> {
        self.repo
            .list_admissions(major_id)
            .await
            .map_err(map_repo_error)
    }

    /// 管理员：新建院校。
    pub async fn create_institution(
        &self,
        actor: &CurrentUser,
        cmd: UpsertInstitution,
    ) -> Result<Uuid, AppError> {
        require_admin(actor)?;
        self.repo
            .create_institution(&cmd)
            .await
            .map_err(map_repo_error)
    }

    /// 管理员：更新院校。
    pub async fn update_institution(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        cmd: UpsertInstitution,
    ) -> Result<(), AppError> {
        require_admin(actor)?;
        self.repo
            .update_institution(id, &cmd)
            .await
            .map_err(map_repo_error)
    }

    /// 管理员：删除院校。
    pub async fn delete_institution(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        self.repo
            .delete_institution(id)
            .await
            .map_err(map_repo_error)
    }

    /// 管理员：新建专业。
    pub async fn create_major(
        &self,
        actor: &CurrentUser,
        cmd: UpsertMajor,
    ) -> Result<Uuid, AppError> {
        require_admin(actor)?;
        validate_major(&cmd)?;
        self.repo.create_major(&cmd).await.map_err(map_repo_error)
    }

    /// 管理员：更新专业（不改所属院校）。
    pub async fn update_major(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        cmd: UpsertMajor,
    ) -> Result<(), AppError> {
        require_admin(actor)?;
        validate_major(&cmd)?;
        self.repo
            .update_major(id, &cmd)
            .await
            .map_err(map_repo_error)
    }

    /// 管理员：删除专业。
    pub async fn delete_major(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        self.repo.delete_major(id).await.map_err(map_repo_error)
    }

    /// 管理员：整组替换某专业的历年分数线。
    ///
    /// 校验：行数上限、年份范围、升学类型枚举、同年同类型不允许重复。
    pub async fn replace_admissions(
        &self,
        actor: &CurrentUser,
        major_id: Uuid,
        rows: Vec<NewAdmission>,
    ) -> Result<(), AppError> {
        require_admin(actor)?;
        if rows.len() > 200 {
            return Err(AppError::validation("单次最多保存 200 条分数线记录"));
        }
        let mut seen = std::collections::HashSet::new();
        for r in &rows {
            if !(1990..=2100).contains(&r.year) {
                return Err(AppError::validation(format!(
                    "年份 {} 超出合理范围",
                    r.year
                )));
            }
            if !ADMISSION_EXAM_TYPES.contains(&r.exam_type.as_str()) {
                return Err(AppError::validation(format!(
                    "升学类型 {} 不合法，仅支持 kaoyan / baoyan / liuxue",
                    r.exam_type
                )));
            }
            if !seen.insert((r.year, r.exam_type.clone())) {
                return Err(AppError::validation(format!(
                    "{} 年的同一升学类型存在重复记录",
                    r.year
                )));
            }
        }
        self.repo
            .replace_admissions(major_id, &rows)
            .await
            .map_err(map_repo_error)
    }

    /// 管理端页头统计（层次计数 + 省份列表）。
    pub async fn admin_stats(
        &self,
        actor: &CurrentUser,
    ) -> Result<InstitutionAdminStats, AppError> {
        require_admin(actor)?;
        self.repo.admin_stats().await.map_err(map_repo_error)
    }

    /// 收藏/取消收藏（toggle），返回操作后的收藏状态。
    pub async fn toggle_favorite(
        &self,
        actor: &CurrentUser,
        institution_id: Uuid,
    ) -> Result<bool, AppError> {
        // 收藏是学生专属动作：教师/管理员只读浏览，写了会污染 study_targets。
        require_student(actor)?;
        self.repo
            .toggle_favorite(actor.user_id, institution_id)
            .await
            .map_err(map_repo_error)
    }

    /// 当前用户收藏列表。
    pub async fn favorites(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<InstitutionSummary>, AppError> {
        self.repo
            .list_favorites(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 专业摘要透出（供 dashboard 等复用）。
    pub fn major_summary_names(detail: &InstitutionDetail) -> Vec<String> {
        detail
            .majors
            .iter()
            .map(|m: &MajorSummary| m.name.clone())
            .collect()
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "institution admin operation denied");
        Err(AppError::forbidden("仅管理员可执行该操作"))
    }
}

/// 专业写入共用校验：名称必填、长度上限。
fn validate_major(cmd: &UpsertMajor) -> Result<(), AppError> {
    let name = cmd.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("请填写专业名称"));
    }
    if name.chars().count() > 50 {
        return Err(AppError::validation("专业名称不能超过 50 字"));
    }
    if let Some(intro) = cmd.intro.as_deref() {
        if intro.chars().count() > 200 {
            return Err(AppError::validation("专业方向简介不能超过 200 字"));
        }
    }
    Ok(())
}

/// 学生专属动作（收藏）的准入校验。
fn require_student(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_student() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "institution student-only operation denied");
        Err(AppError::forbidden("仅学生可收藏院校"))
    }
}

fn map_repo_error(err: crate::domain::ports::RepoError) -> AppError {
    match err {
        crate::domain::ports::RepoError::Unavailable => {
            AppError::service_unavailable("数据库不可用")
        }
        crate::domain::ports::RepoError::Conflict => AppError::validation("名称已存在"),
        crate::domain::ports::RepoError::NotFound => AppError::not_found("资源不存在"),
        crate::domain::ports::RepoError::Database(detail) => {
            tracing::error!(error = %detail, "institution database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

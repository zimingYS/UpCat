//! 招聘职位用例编排。
//!
//! - 学生：只看已发布职位（列表、详情）；
//! - 教师：可见「本人所有状态 + 他人已发布」（他人只读），**只能管理本人发布的职位**，发布即对学生可见；
//! - 管理员：全站职位（跨发布人）查询与增删改，可下架任何职位，统计为全站口径。
//!
//! 教师的数据隔离在服务层按 `mine` 强制注入 `publisher_id = 本人` 或可见性条件，不依赖前端传参；
//! 标签体系复用 `tags.kind = 'job_category'`，写入时由仓储只接受该分类的标签 id。

use std::collections::HashSet;
use std::sync::Arc;

use uuid::Uuid;

use crate::domain::job::{
    JobFacets, JobFilter, JobInput, JobRecord, JobRepo, JobStats, STATUS_DRAFT, STATUS_PUBLISHED,
    is_valid_status,
};
use crate::domain::ports::{PageResult, RepoError, StateOutcome};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 管理范围：管理员看全站，教师只看本人发布的职位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ManageScope {
    All,
    Owned(Uuid),
}

pub struct JobService {
    repo: Arc<dyn JobRepo>,
}

impl JobService {
    pub fn new(repo: Arc<dyn JobRepo>) -> Self {
        Self { repo }
    }

    /// 学生端职位广场：只返回已发布职位。
    pub async fn list_public(&self, filter: JobFilter) -> Result<PageResult<JobRecord>, AppError> {
        let filter = JobFilter {
            status: Some(STATUS_PUBLISHED.to_string()),
            ..filter
        }
        .normalized();
        self.repo.list_jobs(&filter).await.map_err(map_repo_error)
    }

    /// 学生端左侧筛选分面：类目 / 城市 / 月薪档 / 职位类型的计数。
    /// 口径固定为「全部已发布职位」，不随当前已选筛选收窄（与主流招聘站一致）。
    pub async fn facets(&self) -> Result<JobFacets, AppError> {
        self.repo.job_facets().await.map_err(map_repo_error)
    }

    /// 详情页浏览计数 +1（只对已发布职位生效）。
    pub async fn bump_view_count(&self, id: Uuid, published_only: bool) -> Result<(), AppError> {
        self.repo
            .bump_view_count(id, published_only)
            .await
            .map_err(map_repo_error)
    }

    /// 管理端 / 教师端职位列表：管理员全站；教师可选「全部可见」或「我发布的」。
    ///
    /// 教师选「全部」时用 `visible_to` 收窄为「本人所有状态 + 他人已发布」，
    /// 既能看到全站招聘信息做参考，也不会看到别人的草稿。
    pub async fn list_managed(
        &self,
        actor: &CurrentUser,
        mut filter: JobFilter,
        mine_only: bool,
    ) -> Result<PageResult<JobRecord>, AppError> {
        match manage_scope(actor)? {
            ManageScope::All => {}
            ManageScope::Owned(owner) => {
                if mine_only {
                    filter.publisher_id = Some(owner);
                } else {
                    filter.visible_to = Some(owner);
                }
            }
        }
        let filter = filter.normalized();
        if let Some(status) = filter.status.as_deref() {
            // `expired` 是伪状态：已发布但截止日期已过，由 SQL 特判
            if status != "expired" && !is_valid_status(status) {
                return Err(AppError::validation("状态取值非法"));
            }
        }
        self.repo.list_jobs(&filter).await.map_err(map_repo_error)
    }

    /// 职位详情：已发布对所有登录用户可见；草稿/已下架仅管理员与发布人可见。
    pub async fn detail(&self, actor: &CurrentUser, id: Uuid) -> Result<JobRecord, AppError> {
        let job = self
            .repo
            .find_job(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("职位不存在"))?;
        if job.status != STATUS_PUBLISHED && !can_see_unpublished(actor, &job) {
            return Err(AppError::not_found("职位不存在或已下架"));
        }
        Ok(job)
    }

    /// 教师 / 管理员：新建职位。`status` 缺省为草稿，发布人记本人。
    pub async fn create(
        &self,
        actor: &CurrentUser,
        input: JobInput,
        status: Option<String>,
    ) -> Result<Uuid, AppError> {
        manage_scope(actor)?;
        let status = status.unwrap_or_else(|| STATUS_DRAFT.to_string());
        if !is_valid_status(&status) {
            return Err(AppError::validation("状态取值非法"));
        }
        let input = normalize(input)?;
        self.repo
            .create_job(actor.user_id, &input, &status)
            .await
            .map_err(map_repo_error)
    }

    /// 教师 / 管理员：编辑职位（标签为覆盖式重绑）；教师只能改自己的。
    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        input: JobInput,
    ) -> Result<(), AppError> {
        self.load_owned(actor, id).await?;
        let input = normalize(input)?;
        match self
            .repo
            .update_job(id, &input)
            .await
            .map_err(map_repo_error)?
        {
            StateOutcome::Applied | StateOutcome::AlreadyInState => Ok(()),
            StateOutcome::NotFound => Err(AppError::not_found("职位不存在")),
            StateOutcome::Conflict => Err(AppError::business_rule_violation(
                "职位状态已变化，请刷新后重试",
            )),
        }
    }

    /// 教师 / 管理员：上架 / 下架 / 转草稿。
    pub async fn change_status(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        status: &str,
    ) -> Result<(), AppError> {
        self.load_owned(actor, id).await?;
        if !is_valid_status(status) {
            return Err(AppError::validation("状态取值非法"));
        }
        match self
            .repo
            .set_job_status(id, status)
            .await
            .map_err(map_repo_error)?
        {
            StateOutcome::Applied | StateOutcome::AlreadyInState => Ok(()),
            StateOutcome::NotFound => Err(AppError::not_found("职位不存在")),
            StateOutcome::Conflict => Err(AppError::business_rule_violation(
                "职位状态已变化，请刷新后重试",
            )),
        }
    }

    /// 教师 / 管理员：删除职位。
    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        self.load_owned(actor, id).await?;
        if self.repo.delete_job(id).await.map_err(map_repo_error)? {
            Ok(())
        } else {
            Err(AppError::not_found("职位不存在"))
        }
    }

    /// 教师 / 管理员：职位看板统计。
    ///
    /// 教师 `mine_only=false` 时与列表同口径（本人全部 + 他人已发布），
    /// `mine_only=true` 时只看本人；管理员始终全站。
    pub async fn stats(&self, actor: &CurrentUser, mine_only: bool) -> Result<JobStats, AppError> {
        let (publisher_id, visible_to) = match manage_scope(actor)? {
            ManageScope::All => (None, None),
            ManageScope::Owned(owner) => {
                if mine_only {
                    (Some(owner), None)
                } else {
                    (None, Some(owner))
                }
            }
        };
        self.repo
            .job_stats(publisher_id, visible_to)
            .await
            .map_err(map_repo_error)
    }

    /// 读取职位并校验归属：教师不能操作他人发布的职位。
    async fn load_owned(&self, actor: &CurrentUser, id: Uuid) -> Result<JobRecord, AppError> {
        let scope = manage_scope(actor)?;
        let job = self
            .repo
            .find_job(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("职位不存在"))?;
        if let ManageScope::Owned(owner) = scope {
            if job.publisher_id != owner {
                tracing::warn!(
                    user_id = %actor.user_id,
                    job_id = %id,
                    "teacher tried to manage another publisher's job"
                );
                return Err(AppError::forbidden("只能管理自己发布的职位"));
            }
        }
        Ok(job)
    }
}

/// 解析管理范围：管理员全站，教师本人，其余角色拒绝。
fn manage_scope(actor: &CurrentUser) -> Result<ManageScope, AppError> {
    if actor.is_admin() {
        return Ok(ManageScope::All);
    }
    if actor.is_teacher() {
        return Ok(ManageScope::Owned(actor.user_id));
    }
    tracing::warn!(user_id = %actor.user_id, "job manage operation denied");
    Err(AppError::forbidden("仅教师或管理员可管理招聘信息"))
}

/// 未发布职位可见性：管理员或发布人本人。
fn can_see_unpublished(actor: &CurrentUser, job: &JobRecord) -> bool {
    actor.is_admin() || job.publisher_id == actor.user_id
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("职位已存在或状态冲突"),
        RepoError::NotFound => AppError::not_found("职位不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "job database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

/// 字段清洗与校验：去空白、去重、长度上限。
fn normalize(mut input: JobInput) -> Result<JobInput, AppError> {
    input.title = input.title.trim().to_string();
    input.company = input.company.trim().to_string();
    if input.title.is_empty() {
        return Err(AppError::validation("请填写职位名称"));
    }
    if input.title.chars().count() > 80 {
        return Err(AppError::validation("职位名称不超过 80 字"));
    }
    if input.company.is_empty() {
        return Err(AppError::validation("请填写公司名称"));
    }
    if input.company.chars().count() > 60 {
        return Err(AppError::validation("公司名称不超过 60 字"));
    }

    input.employment_type = clean_optional(input.employment_type, 20);
    input.location = clean_optional(input.location, 40);
    input.degree_required = clean_optional(input.degree_required, 20);

    if let Some(min) = input.salary_min {
        if !(0..=1000).contains(&min) {
            return Err(AppError::validation("最低薪资需在 0~1000 之间（单位 K）"));
        }
    }
    if let Some(max) = input.salary_max {
        if !(0..=1000).contains(&max) {
            return Err(AppError::validation("最高薪资需在 0~1000 之间（单位 K）"));
        }
    }
    if let (Some(min), Some(max)) = (input.salary_min, input.salary_max) {
        if min > max {
            return Err(AppError::validation("最低薪资不能高于最高薪资"));
        }
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut skills = Vec::new();
    for skill in input.skills {
        let skill = skill.trim().to_string();
        if skill.is_empty() || skill.chars().count() > 30 {
            continue;
        }
        if seen.insert(skill.clone()) {
            skills.push(skill);
        }
        if skills.len() >= 20 {
            break;
        }
    }
    input.skills = skills;

    input.description = input.description.trim().to_string();
    if input.description.chars().count() > 5000 {
        return Err(AppError::validation("职位描述不超过 5000 字"));
    }

    let mut seen_tags: HashSet<Uuid> = HashSet::new();
    input.tag_ids = input
        .tag_ids
        .into_iter()
        .filter(|id| seen_tags.insert(*id))
        .take(10)
        .collect();

    Ok(input)
}

fn clean_optional(value: Option<String>, max_chars: usize) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && v.chars().count() <= max_chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> JobInput {
        JobInput {
            title: "  Java 后端 ".into(),
            company: " 字节跳动 ".into(),
            employment_type: Some(" ".into()),
            location: Some("北京".into()),
            salary_min: Some(20),
            salary_max: Some(40),
            degree_required: Some("本科".into()),
            skills: vec!["Java".into(), " Java ".into(), "".into(), "MySQL".into()],
            description: " 负责服务端开发 ".into(),
            deadline: None,
            tag_ids: vec![Uuid::new_v4(), Uuid::new_v4()],
        }
    }

    #[test]
    fn normalize_trims_and_dedupes() {
        let input = normalize(sample()).expect("valid");
        assert_eq!(input.title, "Java 后端");
        assert_eq!(input.company, "字节跳动");
        assert_eq!(input.employment_type, None);
        assert_eq!(input.skills, vec!["Java".to_string(), "MySQL".to_string()]);
        assert_eq!(input.description, "负责服务端开发");
    }

    #[test]
    fn normalize_rejects_empty_title() {
        let mut input = sample();
        input.title = "   ".into();
        assert!(normalize(input).is_err());
    }

    #[test]
    fn normalize_rejects_salary_inversion() {
        let mut input = sample();
        input.salary_min = Some(50);
        input.salary_max = Some(30);
        assert!(normalize(input).is_err());
    }

    fn actor(role: &str, user_id: Uuid) -> CurrentUser {
        use crate::domain::user::{Role, RoleAssignment, Scope};
        CurrentUser {
            user_id,
            username: role.to_string(),
            roles: vec![RoleAssignment {
                role: Role::from_str(role).expect("valid role"),
                scope: Scope {
                    scope_type: "global".into(),
                    scope_id: None,
                },
            }],
        }
    }

    #[test]
    fn teacher_scope_is_owned_by_self() {
        let id = Uuid::new_v4();
        assert!(matches!(
            manage_scope(&actor("teacher", id)),
            Ok(ManageScope::Owned(owner)) if owner == id
        ));
    }

    #[test]
    fn admin_scope_covers_all_publishers() {
        let id = Uuid::new_v4();
        assert!(matches!(
            manage_scope(&actor("admin", id)),
            Ok(ManageScope::All)
        ));
    }

    #[test]
    fn student_cannot_manage_jobs() {
        let id = Uuid::new_v4();
        assert!(manage_scope(&actor("student", id)).is_err());
    }
}

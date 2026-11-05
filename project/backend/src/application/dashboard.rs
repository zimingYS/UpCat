//! 首页聚合用例编排：单请求聚合个人信息、当日课表与本人报修汇总。
//!
//! "为什么"：
//! - 聚合/降级/鉴权全部留在本层与 `domain`，Handler 只做参数与 DTO 转换；
//! - **部分降级**：仅"无当前学期"（`SCHEDULE_SEMESTER_NOT_FOUND`）把课表降级为空数组并整体 200，
//!   因为首页不应因"当前没有学期"而打不开；其余错误（尤其数据库不可用）**必须原样透传**，
//!   绝不允许伪装成"空数据"（否则前端会把故障当正常）。
//! - 身份与学校范围只取自认证上下文，**不读取**任何请求参数中的身份字段。

use std::sync::Arc;

use chrono::NaiveDate;

use crate::application::schedule::{ScheduleCourse, ScheduleService};
use crate::domain::dashboard::{DashboardProfile, RepairSummary, project_repair_summary};
use crate::domain::ports::{RepairSummaryRepo, RepoError, SchoolRepo};
use crate::domain::user::{CurrentUser, Profile};
use crate::error::{AppError, ErrorCode};

/// 首页聚合视图（领域视图，**非** SQLx 实体）。
#[derive(Debug, Clone)]
pub struct DashboardView {
    pub profile: DashboardProfile,
    pub today_schedule: Vec<ScheduleCourse>,
    pub repair_summary: RepairSummary,
}

/// 首页聚合服务。
pub struct DashboardService {
    schools: Arc<dyn SchoolRepo>,
    summaries: Arc<dyn RepairSummaryRepo>,
    schedule: Arc<ScheduleService>,
}

impl DashboardService {
    pub fn new(
        schools: Arc<dyn SchoolRepo>,
        summaries: Arc<dyn RepairSummaryRepo>,
        schedule: Arc<ScheduleService>,
    ) -> Self {
        Self {
            schools,
            summaries,
            schedule,
        }
    }

    /// 加载当前登录学生的首页聚合数据。
    pub async fn load(
        &self,
        user: &CurrentUser,
        profile: Option<&Profile>,
        date: NaiveDate,
    ) -> Result<DashboardView, AppError> {
        // 权限口径（D-D1 建议默认）：仅学生使用学生首页；管理员走管理端聚合。
        if user.is_admin() {
            return Err(AppError::forbidden("仅学生可访问首页聚合"));
        }

        let display_name = profile
            .and_then(|value| value.display_name.clone())
            .or_else(|| Some(user.username.clone()));

        // 无学校归属时不查库，直接以空值返回（避免无谓查询与误导性默认名）。
        let school_name = match user.school_id {
            Some(school_id) => self
                .schools
                .find_name(school_id)
                .await
                .map_err(map_repo_error)?,
            None => None,
        };

        let today_schedule = match self.schedule.today_schedule(user.user_id, date, None).await {
            Ok(view) => view.courses,
            Err(err) if err.error_code() == ErrorCode::ScheduleSemesterNotFound => Vec::new(),
            Err(other) => return Err(other),
        };

        let counts = self
            .summaries
            .count_by_creator(user.user_id)
            .await
            .map_err(map_repo_error)?;

        Ok(DashboardView {
            profile: DashboardProfile {
                display_name,
                school_name,
            },
            today_schedule,
            repair_summary: project_repair_summary(&counts),
        })
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 只读聚合不期望唯一冲突，出现即视为内部异常（不泄露细节）。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "dashboard read failed");
            AppError::internal("服务内部错误")
        }
    }
}

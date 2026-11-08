//! 首页聚合用例编排：单请求聚合个人信息。
//!
//! 身份与学校范围只取自认证上下文，**不读取**任何请求参数中的身份字段。

use std::sync::Arc;

use chrono::NaiveDate;

use crate::domain::dashboard::{AdminRecentDoc, AdminStats, DashboardProfile};
use crate::domain::ports::{AdminDashboardRepo, SchoolRepo};
use crate::domain::user::{CurrentUser, Profile};
use crate::error::{AppError, repo_error_to_app};

/// 首页聚合视图（领域视图，**非** SQLx 实体）。
#[derive(Debug, Clone)]
pub struct DashboardView {
    pub profile: DashboardProfile,
}

/// 首页聚合服务。
pub struct DashboardService {
    schools: Arc<dyn SchoolRepo>,
}

impl DashboardService {
    pub fn new(schools: Arc<dyn SchoolRepo>) -> Self {
        Self { schools }
    }

    /// 加载当前登录学生的首页聚合数据。
    pub async fn load(
        &self,
        user: &CurrentUser,
        profile: Option<&Profile>,
        _date: NaiveDate,
    ) -> Result<DashboardView, AppError> {
        if user.is_admin() {
            return Err(AppError::forbidden("仅学生可访问首页聚合"));
        }

        let display_name = profile
            .and_then(|value| value.display_name.clone())
            .or_else(|| Some(user.username.clone()));

        let school_name = match user.school_id {
            Some(school_id) => self
                .schools
                .find_name(school_id)
                .await
                .map_err(|e| repo_error_to_app(e, "dashboard"))?,
            None => None,
        };

        Ok(DashboardView {
            profile: DashboardProfile {
                display_name,
                school_name,
            },
        })
    }
}

/// 管理员工作台视图（领域视图，**非** SQLx 实体）。
#[derive(Debug, Clone)]
pub struct AdminDashboardView {
    pub stats: AdminStats,
    pub recent_documents: Vec<AdminRecentDoc>,
}

/// 工作台「最近文档」展示条数。
const RECENT_DOCUMENT_LIMIT: i64 = 5;

/// 管理员工作台服务（只读聚合；越权校验在 API 层先行）。
pub struct AdminDashboardService {
    repo: Arc<dyn AdminDashboardRepo>,
}

impl AdminDashboardService {
    pub fn new(repo: Arc<dyn AdminDashboardRepo>) -> Self {
        Self { repo }
    }

    /// 加载工作台统计卡片与最近入库文档。
    pub async fn load(&self) -> Result<AdminDashboardView, AppError> {
        let stats = self
            .repo
            .load_stats()
            .await
            .map_err(|e| repo_error_to_app(e, "admin_dashboard"))?;
        let recent_documents = self
            .repo
            .recent_documents(RECENT_DOCUMENT_LIMIT)
            .await
            .map_err(|e| repo_error_to_app(e, "admin_dashboard"))?;
        Ok(AdminDashboardView {
            stats,
            recent_documents,
        })
    }
}

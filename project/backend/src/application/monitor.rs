//! 智能体运行记录用例编排（只读，管理端）。
//!
//! 数据所有权归 AI 引擎：本层只查询 `agent_runs`，不写入、不修正。
//! 引擎未接入时列表为空是**真实状态**，接口照常返回 200 + `total: 0`，
//! 前端据此展示空态而不是错误页。

use std::sync::Arc;

use uuid::Uuid;

use crate::domain::agent_run::{
    AgentRunFilter, AgentRunRecord, AgentRunRepo, AgentRunStats, NodeEvent, parse_node_stats,
};
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::AppError;

pub struct AgentRunService {
    repo: Arc<dyn AgentRunRepo>,
}

impl AgentRunService {
    pub fn new(repo: Arc<dyn AgentRunRepo>) -> Self {
        Self { repo }
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: AgentRunFilter,
    ) -> Result<(Vec<AgentRunRecord>, i64), AppError> {
        require_admin(actor)?;
        let items = self.repo.list(&filter).await.map_err(map_repo_error)?;
        let total = self.repo.count(&filter).await.map_err(map_repo_error)?;
        Ok((items, total))
    }

    pub async fn stats(&self, actor: &CurrentUser) -> Result<AgentRunStats, AppError> {
        require_admin(actor)?;
        self.repo.stats().await.map_err(map_repo_error)
    }

    /// 运行详情 + 节点事件（由 `node_stats` 宽松解析）。
    pub async fn detail(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<(AgentRunRecord, Vec<NodeEvent>), AppError> {
        require_admin(actor)?;
        let record = self
            .repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("运行记录不存在"))?;
        let events = parse_node_stats(&record.node_stats);
        Ok((record, events))
    }

    /// 删除单条运行记录（仅清理监控数据，不影响会话与消息）。
    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        let deleted = self.repo.delete(id).await.map_err(map_repo_error)?;
        if !deleted {
            return Err(AppError::not_found("运行记录不存在"));
        }
        Ok(())
    }

    /// 清空运行记录；`status` 非空时只清该状态，返回删除条数。
    pub async fn clear(&self, actor: &CurrentUser, status: Option<&str>) -> Result<u64, AppError> {
        require_admin(actor)?;
        self.repo.clear(status).await.map_err(map_repo_error)
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "agent run query denied");
        Err(AppError::forbidden("仅管理员可查看智能体运行记录"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("运行记录状态冲突"),
        RepoError::NotFound => AppError::not_found("运行记录不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "agent run database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

//! 待办领域模型与仓储端口。
//!
//! 实体 `TodoItem` 为领域视图（非 SQLx 行）；端口 `TodoRepo` 由 `infrastructure` 实现，
//! 供 `application` 依赖。`source`/`status` 以 `String` 承载，合法取值由数据库 CHECK 约束保证。

use async_trait::async_trait;
use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 待办实体（领域视图，**非** SQLx 行结构）。
#[derive(Debug, Clone)]
pub struct TodoItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub title: String,
    pub source: String,
    pub deadline: NaiveDate,
    pub status: String,
}

/// 新建待办命令（身份由用例从认证上下文注入，不信任请求体）。
#[derive(Debug, Clone)]
pub struct NewTodo {
    pub user_id: Uuid,
    pub title: String,
    pub deadline: NaiveDate,
}

/// 待办统计（今日到期、本周到期、已完成）。
#[derive(Debug, Clone, Serialize)]
pub struct TodoStats {
    pub today: i64,
    pub week: i64,
    pub done: i64,
}

/// 待办仓储端口：按用户隔离的增删改查与统计。
#[async_trait]
pub trait TodoRepo: Send + Sync {
    async fn list_by_user(&self, user_id: Uuid) -> RepoResult<Vec<TodoItem>>;
    async fn stats_by_user(&self, user_id: Uuid) -> RepoResult<TodoStats>;
    async fn create(&self, cmd: &NewTodo) -> RepoResult<TodoItem>;
    /// 标记完成；返回是否有行被更新（用于区分"不存在/非本人"与"成功"）。
    async fn complete(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool>;
    /// 删除；返回是否有行被删除。
    async fn delete(&self, id: Uuid, user_id: Uuid) -> RepoResult<bool>;
}
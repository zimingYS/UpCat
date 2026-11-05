//! 我的申请领域模型与端口。
//!
//! "为什么"：申请（applications）是学生视角的只读聚合（列表 + 详情 + 流程历史），
//! 状态由后台流转，本模块不承载状态机；归属隔离以 `applicant_id` 为硬边界，
//! 越权访问不泄露资源存在性（统一 404）。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;
use crate::domain::repair::{Page, PageResult};

/// 受控状态（对齐迁移文件 CHECK 约束）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationStatus {
    Pending,
    Processing,
    WaitConfirm,
    Done,
    Cancelled,
}

impl ApplicationStatus {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "processing" => Some(Self::Processing),
            "wait_confirm" => Some(Self::WaitConfirm),
            "done" => Some(Self::Done),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Processing => "processing",
            Self::WaitConfirm => "wait_confirm",
            Self::Done => "done",
            Self::Cancelled => "cancelled",
        }
    }
}

/// 列表项（我的申请列表，对齐前端 `ApplicationItem`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationItem {
    pub id: Uuid,
    pub r#type: String,
    pub title: String,
    pub status: String,
    pub submitted_at: DateTime<Utc>,
}

/// 详情（对齐前端 `ApplicationDetail` 去除 history）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationDetail {
    pub id: Uuid,
    pub r#type: String,
    pub title: String,
    pub status: String,
    pub submitted_at: DateTime<Utc>,
    pub content: String,
}

/// 流程节点（对齐前端 `ProcessNode`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessNode {
    pub id: Uuid,
    pub action: String,
    pub operator: String,
    pub time: DateTime<Utc>,
    pub remark: String,
}

/// 我的申请仓储：只读聚合，写入由后台其他流程负责。
#[async_trait]
pub trait ApplicationRepo: Send + Sync {
    /// 列表：`status_filter` 为 `None`/`"all"` 时不按状态过滤。
    async fn list_by_applicant(
        &self,
        applicant_id: Uuid,
        status_filter: Option<String>,
        page: Page,
    ) -> RepoResult<PageResult<ApplicationItem>>;

    /// 详情：同时校验归属（`id` + `applicant_id`），不匹配返回 `None`（不泄露存在性）。
    async fn find_detail(
        &self,
        id: Uuid,
        applicant_id: Uuid,
    ) -> RepoResult<Option<ApplicationDetail>>;

    /// 流程历史（按时间升序，事件只追加）。
    async fn list_events(&self, application_id: Uuid) -> RepoResult<Vec<ProcessNode>>;
}

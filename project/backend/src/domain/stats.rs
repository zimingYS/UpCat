//! 管理端大盘聚合的领域值对象与仓储端口。
//!
//! 大盘只读：所有数字都来自业务表的实时聚合，**不做任何前端硬编码兜底**；
//! 某一项无数据时返回 0（而不是空对象），前端直接渲染即可。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 账号规模。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserStats {
    pub total: i64,
    pub students: i64,
    pub teachers: i64,
    pub admins: i64,
    pub active: i64,
}

/// 职位规模。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobStats {
    pub total: i64,
    pub published: i64,
    pub draft: i64,
    pub closed: i64,
}

/// 知识库规模。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KnowledgeStats {
    pub documents: i64,
    /// 有效片段数（`superseded_at IS NULL`）
    pub chunks: i64,
    pub pending_review: i64,
    /// 已完成向量化的片段数；为 0 表示检索走关键词兜底
    pub embedded_chunks: i64,
}

/// 投递漏斗（无数据时全 0）。
///
/// 各分段与 `total` 口径一致：`total` = 六段之和（`withdrawn` 撤回记录极少，
/// 归入 `rejected` 的「已结束」统计，避免出现总数大于分段和的缺口）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApplicationStats {
    pub total: i64,
    pub submitted: i64,
    pub screening: i64,
    pub interview: i64,
    /// 已发 Offer、学生尚未答复
    pub offer: i64,
    /// 学生已接受 Offer
    pub accepted: i64,
    /// 已拒绝 / 已撤回
    pub rejected: i64,
}

/// 学生毕业去向构成（`career_outcomes` 按 `kind` 聚合）。
///
/// `total` 为已填报去向的学生数，与 `users.students` 的差额即「未填报」。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OutcomeStats {
    pub total: i64,
    pub employment: i64,
    pub further_study: i64,
    pub job_hunting: i64,
    /// 已填报但教师尚未确认的条数
    pub pending_review: i64,
}

/// 职位类目分布（`tags.kind='job_category'`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryCount {
    pub name: String,
    pub count: i64,
}

/// 最近上传的知识库文档。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentDocument {
    pub id: Uuid,
    pub title: String,
    pub publish_status: String,
    pub created_at: DateTime<Utc>,
}

/// 管理端大盘聚合视图。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdminOverview {
    pub users: UserStats,
    pub jobs: JobStats,
    pub knowledge: KnowledgeStats,
    pub applications: ApplicationStats,
    pub outcomes: OutcomeStats,
    pub job_categories: Vec<CategoryCount>,
    pub recent_documents: Vec<RecentDocument>,
}

/// 大盘只读仓储端口。
#[async_trait]
pub trait StatsRepo: Send + Sync {
    async fn overview(&self) -> RepoResult<AdminOverview>;
}

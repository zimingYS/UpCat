//! 霍兰德职业兴趣测评领域模型与仓储端口。
//!
//! `holland_results` 是只追加表：每次测评落一条新记录，不覆盖历史；
//! 「最近一次」按 `created_at DESC` 取，学生看板与测评页共用同一数据源。

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 六维兴趣代码（RIASEC）固定顺序；雷达图与兴趣代码都按此顺序生成。
pub const HOLLAND_DIMENSIONS: [&str; 6] = ["R", "I", "A", "S", "E", "C"];

#[derive(Debug, Clone)]
pub struct HollandResult {
    pub id: Uuid,
    pub code: String,
    pub answers: Value,
    pub scores: Value,
    pub created_at: DateTime<Utc>,
    /// AI 深度解读；为空表示尚未生成（前端展示「生成深度报告」按钮）。
    pub ai_report: Option<Value>,
}

/// 一次测评提交命令（分数由上层校验，代码由上层计算，仓储只负责落库）。
#[derive(Debug, Clone)]
pub struct NewHollandResult {
    pub answers: Value,
    pub scores: Value,
    pub code: String,
}

#[async_trait::async_trait]
pub trait HollandRepo: Send + Sync {
    /// 最近一次测评；未测评返回 None。
    async fn latest(&self, student_id: Uuid) -> RepoResult<Option<HollandResult>>;
    /// 只追加写入一条测评结果。
    async fn submit(
        &self,
        student_id: Uuid,
        input: &NewHollandResult,
    ) -> RepoResult<HollandResult>;
    /// 把 AI 深度解读写回指定测评记录（仅限本人记录）。
    async fn save_ai_report(
        &self,
        id: Uuid,
        student_id: Uuid,
        report: &Value,
    ) -> RepoResult<()>;
}

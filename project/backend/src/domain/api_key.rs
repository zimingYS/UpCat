//! API Key 领域模型与仓储端口。
//!
//! 管理端维护 AI 模型供应商密钥与余额；余额变动追加一条日志，
//! 便于追踪消耗与充值。完整密钥仅存于 `full_key`，对外只暴露 `masked_key`。

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// API Key 记录。
#[derive(Debug, Clone)]
pub struct ApiKeyRecord {
    pub id: Uuid,
    pub provider: String,
    /// 脱敏密钥（sk-****...a3f2），列表展示用。
    pub masked_key: String,
    /// `active` / `error` / `exhausted`
    pub status: String,
    /// 当前余额（元）。
    pub balance: f64,
    pub remark: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 余额变动日志。
#[derive(Debug, Clone)]
pub struct BalanceLogRecord {
    pub id: Uuid,
    pub api_key_id: Uuid,
    pub provider: String,
    /// `consume` / `recharge` / `alert`
    pub change_type: String,
    /// 变动金额（消耗为负、充值为正、告警为 0）。
    pub delta: f64,
    /// 变动后余额。
    pub balance_after: f64,
    pub remark: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 新建 API Key 命令。
#[derive(Debug, Clone)]
pub struct NewApiKey {
    pub provider: String,
    pub full_key: String,
    pub remark: Option<String>,
}

/// 更新 API Key 命令（`None` 表示不改）。
#[derive(Debug, Clone, Default)]
pub struct ApiKeyPatch {
    pub provider: Option<String>,
    pub full_key: Option<String>,
    pub status: Option<String>,
    pub remark: Option<String>,
}

/// API Key 仓储端口。
#[async_trait::async_trait]
pub trait ApiKeyRepo: Send + Sync {
    async fn list(&self) -> RepoResult<Vec<ApiKeyRecord>>;
    async fn count(&self) -> RepoResult<i64>;
    async fn find(&self, id: Uuid) -> RepoResult<Option<ApiKeyRecord>>;
    async fn create(&self, cmd: &NewApiKey) -> RepoResult<ApiKeyRecord>;
    async fn update(&self, id: Uuid, patch: &ApiKeyPatch) -> RepoResult<ApiKeyRecord>;
    async fn delete(&self, id: Uuid) -> RepoResult<bool>;
    /// 余额变动日志（全部 Key，按时间倒序，最多 limit 条）。
    async fn balance_logs(&self, limit: i64) -> RepoResult<Vec<BalanceLogRecord>>;
}

/// 允许的 API Key 状态。
pub const API_KEY_STATUSES: [&str; 3] = ["active", "error", "exhausted"];

/// 将完整密钥脱敏为 `前2位****...后4位`。
pub fn mask_key(full: &str) -> String {
    let len = full.len();
    if len <= 6 {
        return "****".to_string();
    }
    let prefix = &full[..2];
    let suffix = &full[len - 4..];
    format!("{prefix}****...{suffix}")
}

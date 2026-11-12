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
    /// 最近一次成功查询余额的时间；`None` 表示从未查过（此时 `balance` 不可信）。
    pub balance_checked_at: Option<DateTime<Utc>>,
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
    /// 余额变动日志（全部 Key，按时间倒序，分页；返回 `(items, total)`）。
    async fn balance_logs(
        &self,
        page: u32,
        page_size: u32,
    ) -> RepoResult<(Vec<BalanceLogRecord>, i64)>;
    /// 删除单条余额变动日志；返回是否真的删了。
    async fn delete_balance_log(&self, id: Uuid) -> RepoResult<bool>;
    /// 清空全部余额变动日志，返回删除条数。
    async fn clear_balance_logs(&self) -> RepoResult<u64>;
    /// 读取明文密钥；仅供余额查询等内部用途，绝不出现在 API 出参里。
    async fn full_key(&self, id: Uuid) -> RepoResult<Option<String>>;
    /// 按供应商别名取「当前可用」的密钥 `(provider, full_key)`。
    ///
    /// 用于联网搜索这类**运行时需要密钥**的能力：管理端是唯一事实来源，
    /// Python 侧经内网接口回查，后台换 key 立即生效（不必重启服务）。
    /// 只看 `status = 'active'`，多条命中时取最近更新的一条。
    async fn find_active_by_aliases(
        &self,
        aliases: &[String],
    ) -> RepoResult<Option<(String, String)>>;
    /// 写入查询到的余额、同步状态，并标记查询时间。
    async fn set_balance(&self, id: Uuid, balance: f64, status: &str) -> RepoResult<ApiKeyRecord>;
    /// 追加一条余额变动日志。
    async fn append_balance_log(
        &self,
        id: Uuid,
        change_type: &str,
        delta: f64,
        balance_after: f64,
        remark: Option<&str>,
    ) -> RepoResult<()>;
}

/// 余额查询失败分类。
///
/// 供应商是否提供余额接口差异极大：DeepSeek 有 `/user/balance`，
/// 硅基流动的 `/v1/user/info` 已官方下线，OpenAI 的用量接口只认 session key。
/// 因此"查不到"必须作为一种正常结果向上表达，而不是报错或伪造 0。
#[derive(Debug, Clone)]
pub enum ProbeError {
    /// 该供应商没有可用的余额查询接口（含原因说明）。
    Unsupported(String),
    /// 密钥无效或无权访问（401/403）。
    Unauthorized(String),
    /// 网络/上游异常，可重试。
    Upstream(String),
}

impl ProbeError {
    /// 面向管理端的可读提示。
    pub fn message(&self) -> &str {
        match self {
            Self::Unsupported(m) | Self::Unauthorized(m) | Self::Upstream(m) => m,
        }
    }
}

/// 供应商余额查询端口。
#[async_trait::async_trait]
pub trait BalanceProbe: Send + Sync {
    async fn fetch(&self, provider: &str, full_key: &str) -> Result<f64, ProbeError>;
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

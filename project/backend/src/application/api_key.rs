//! API Key 管理用例编排（仅管理员）。
//!
//! 权限：所有操作仅管理员；列表只返回脱敏值，明文仅在「查看」时单条返回并写审计。
//! 生效：新增 / 修改 / 删除后立刻让运行时密钥缓存失效，无需重启或等待 TTL。

use std::sync::Arc;

use uuid::Uuid;

use crate::config::AppConfig;
use crate::domain::api_key::{
    API_KEY_STATUSES, ApiKeyPatch, ApiKeyRecord, ApiKeyRepo, BalanceLogRecord, BalanceProbe,
    NewApiKey, ProbeError,
};
use crate::domain::ports::{AuditEntry, AuditRepo, RepoError};
use crate::domain::user::CurrentUser;
use crate::error::AppError;
use crate::infrastructure::runtime_key;

const MAX_PROVIDER_LEN: usize = 50;
const MAX_KEY_LEN: usize = 200;
const MAX_REMARK_LEN: usize = 200;

/// 联网搜索密钥的规范展示名（管理端列表里显示这个）。
pub const SEARCH_PROVIDER_LABEL: &str = "火山豆包";
/// 认作「联网搜索密钥」的供应商别名，避免用户手填的写法对不上。
const SEARCH_PROVIDER_ALIASES: &[&str] = &["火山豆包", "豆包搜索", "doubao", "volcengine-search"];

/// 余额刷新结果。
///
/// 供应商不支持查询时不是错误：`record` 原样返回、`warning` 说明原因，
/// 前端据此显示「未查询」而不是伪造的 ¥0.00。
pub struct BalanceRefresh {
    pub record: ApiKeyRecord,
    pub warning: Option<String>,
}

/// 运行时密钥槽位：三个功能链路（对话 / 向量化 / 联网搜索）各对应一个**恒定显示**的槽。
///
/// 管理端列表只展示数据库里已有的记录——env 未配置时一台新机器上一条都不剩，
/// 容易误读成「功能丢了」。槽位从运行配置推导，无论是否已配 Key 都恒定出现，
/// 管理员对着槽位填 Key 即可，保存立即生效（与运行时取密钥同一套别名解析）。
#[derive(Debug, Clone)]
pub struct KeySlot {
    /// 运行时密钥类别：`llm` / `embedding` / `search`。
    pub kind: &'static str,
    /// 用途标签：对话 / 向量化 / 联网搜索。
    pub usage: &'static str,
    /// 期望的供应商名（运行配置推导）；填 Key 时建议直接用这个名字，别名才对得上。
    pub provider_hint: String,
    /// 该链路当前配置的服务地址（联网搜索无）。
    pub base_url: Option<String>,
    pub has_key: bool,
    /// 命中的记录供应商名。
    pub provider: Option<String>,
    /// 命中记录的脱敏密钥。
    pub masked_key: Option<String>,
}

pub struct ApiKeyService {
    repo: Arc<dyn ApiKeyRepo>,
    probe: Arc<dyn BalanceProbe>,
    audit: Option<Arc<dyn AuditRepo>>,
}

impl ApiKeyService {
    pub fn new(repo: Arc<dyn ApiKeyRepo>, probe: Arc<dyn BalanceProbe>) -> Self {
        Self {
            repo,
            probe,
            audit: None,
        }
    }

    /// 带审计的构造（生产环境用这个：查看明文密钥要留痕）。
    pub fn with_audit(
        repo: Arc<dyn ApiKeyRepo>,
        probe: Arc<dyn BalanceProbe>,
        audit: Arc<dyn AuditRepo>,
    ) -> Self {
        Self {
            repo,
            probe,
            audit: Some(audit),
        }
    }

    pub async fn list(&self, actor: &CurrentUser) -> Result<Vec<ApiKeyRecord>, AppError> {
        require_admin(actor)?;
        self.repo.list().await.map_err(map_repo_error)
    }

    pub async fn create(
        &self,
        actor: &CurrentUser,
        cmd: NewApiKey,
    ) -> Result<ApiKeyRecord, AppError> {
        require_admin(actor)?;
        let provider = cmd.provider.trim();
        if provider.is_empty() || provider.chars().count() > MAX_PROVIDER_LEN {
            return Err(AppError::validation("供应商名称不能为空且不超过 50 字"));
        }
        let full_key = cmd.full_key.trim();
        if full_key.is_empty() || full_key.chars().count() > MAX_KEY_LEN {
            return Err(AppError::validation("密钥不能为空且不超过 200 字"));
        }
        let remark = cmd
            .remark
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(r) = remark
            && r.chars().count() > MAX_REMARK_LEN
        {
            return Err(AppError::validation(format!(
                "备注不能超过 {MAX_REMARK_LEN} 字"
            )));
        }
        let cmd = NewApiKey {
            provider: provider.to_string(),
            full_key: full_key.to_string(),
            remark: remark.map(|s| s.to_string()),
        };
        let record = self.repo.create(&cmd).await.map_err(map_repo_error)?;
        // 新密钥立即参与运行时解析（对话 / 向量化 / 联网搜索）
        runtime_key::invalidate();
        Ok(record)
    }

    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        patch: ApiKeyPatch,
    ) -> Result<ApiKeyRecord, AppError> {
        require_admin(actor)?;
        if let Some(status) = patch.status.as_deref()
            && !API_KEY_STATUSES.contains(&status)
        {
            return Err(AppError::validation(
                "状态只允许 active / error / exhausted",
            ));
        }
        let patch = ApiKeyPatch {
            provider: patch
                .provider
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
            full_key: patch
                .full_key
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty()),
            status: patch.status.filter(|s| !s.is_empty()),
            remark: patch.remark.map(|r| r.trim().to_string()),
        };
        let record = self.repo.update(id, &patch).await.map_err(map_repo_error)?;
        // 改完即生效：运行时缓存立刻作废，无需重启或等 60 秒
        runtime_key::invalidate();
        Ok(record)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        let deleted = self.repo.delete(id).await.map_err(map_repo_error)?;
        if !deleted {
            return Err(AppError::not_found("API Key 不存在"));
        }
        runtime_key::invalidate();
        Ok(())
    }

    /// 取单条密钥明文（管理员显式点击「查看」时才调用），并写一条审计。
    ///
    /// 明文**不**进入列表接口，避免后台随手截图或日志泄露；
    /// 每次查看都留痕，事后能追到是谁在什么时候看了哪个供应商的密钥。
    pub async fn reveal(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        request_id: Option<&str>,
    ) -> Result<(ApiKeyRecord, String), AppError> {
        require_admin(actor)?;
        let record = self
            .repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("API Key 不存在"))?;
        let full_key = self
            .repo
            .full_key(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("API Key 不存在"))?;

        if let Some(audit) = &self.audit {
            let entry = AuditEntry {
                actor_id: actor.user_id,
                action: "api_key.reveal".to_string(),
                resource_type: "api_key".to_string(),
                resource_id: id,
                request_id: request_id.map(str::to_string),
                metadata: Some(format!("{{\"provider\":\"{}\"}}", record.provider)),
            };
            if let Err(err) = audit.record(&entry).await {
                // 审计失败不阻断查看，但必须留警告日志
                tracing::warn!(api_key_id = %id, error = ?err, "api key reveal audit failed");
            }
        }
        Ok((record, full_key))
    }

    /// 刷新余额：向真实供应商余额接口发起查询并落库。
    ///
    /// 三种结果：
    /// - 查到 → 更新 `balance`/`balance_checked_at`，按差额追加一条 `consume`/`recharge` 日志；
    /// - 供应商无查询接口 → 记录不变，`warning` 说明原因（前端显示「未查询」）；
    /// - 密钥失效（401）→ 状态置 `error`，提示重新填写。
    pub async fn refresh_balance(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<BalanceRefresh, AppError> {
        require_admin(actor)?;
        let record = self
            .repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("API Key 不存在"))?;
        let full_key = self
            .repo
            .full_key(id)
            .await
            .map_err(map_repo_error)?
            .unwrap_or_default();

        match self.probe.fetch(&record.provider, &full_key).await {
            Ok(raw) => {
                let balance = round2(raw);
                let checked_before = record.balance_checked_at.is_some();
                // 首次查询没有对比基准，不记消耗，只落基线。
                let delta = if checked_before {
                    round2(balance - record.balance)
                } else {
                    0.0
                };
                let status = if balance <= 0.0 {
                    "exhausted"
                } else if record.status == "exhausted" {
                    "active"
                } else {
                    record.status.as_str()
                };
                let updated = self
                    .repo
                    .set_balance(id, balance, status)
                    .await
                    .map_err(map_repo_error)?;

                if !checked_before {
                    self.log_balance(id, "alert", 0.0, balance, "首次查询余额基线")
                        .await?;
                } else if delta.abs() >= 0.01 {
                    let change_type = if delta < 0.0 { "consume" } else { "recharge" };
                    self.log_balance(id, change_type, delta, balance, "余额自动查询")
                        .await?;
                }
                tracing::info!(
                    api_key_id = %id,
                    provider = %record.provider,
                    balance,
                    delta,
                    "api key balance refreshed"
                );
                Ok(BalanceRefresh {
                    record: updated,
                    warning: None,
                })
            }
            Err(ProbeError::Unsupported(message)) => Ok(BalanceRefresh {
                record,
                warning: Some(message),
            }),
            Err(ProbeError::Unauthorized(message)) => {
                let patch = ApiKeyPatch {
                    status: Some("error".to_string()),
                    ..Default::default()
                };
                let updated = self.repo.update(id, &patch).await.map_err(map_repo_error)?;
                Ok(BalanceRefresh {
                    record: updated,
                    warning: Some(message),
                })
            }
            Err(ProbeError::Upstream(message)) => Ok(BalanceRefresh {
                record,
                warning: Some(message),
            }),
        }
    }

    async fn log_balance(
        &self,
        id: Uuid,
        change_type: &str,
        delta: f64,
        balance_after: f64,
        remark: &str,
    ) -> Result<(), AppError> {
        self.repo
            .append_balance_log(id, change_type, delta, balance_after, Some(remark))
            .await
            .map_err(map_repo_error)
    }

    pub async fn balance_logs(
        &self,
        actor: &CurrentUser,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<BalanceLogRecord>, i64), AppError> {
        require_admin(actor)?;
        let page = page.max(1);
        let page_size = page_size.clamp(1, 100);
        self.repo
            .balance_logs(page, page_size)
            .await
            .map_err(map_repo_error)
    }

    /// 删除单条余额变动日志（仅清理审计记录，不影响密钥余额）。
    pub async fn delete_balance_log(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        let deleted = self
            .repo
            .delete_balance_log(id)
            .await
            .map_err(map_repo_error)?;
        if !deleted {
            return Err(AppError::not_found("余额记录不存在"));
        }
        Ok(())
    }

    /// 清空全部余额变动日志，返回删除条数。
    pub async fn clear_balance_logs(&self, actor: &CurrentUser) -> Result<u64, AppError> {
        require_admin(actor)?;
        self.repo.clear_balance_logs().await.map_err(map_repo_error)
    }

    /// 按类别取运行时密钥 `(provider, full_key)`。
    ///
    /// `kind`：`llm`（对话）/ `embedding`（向量化）/ 其他一律按 `search`（联网搜索）。
    /// 供内网只读接口使用——Python 侧与 Rust 侧都靠它实现「后台换 key 立即生效」。
    pub async fn key_for_kind(
        &self,
        kind: &str,
        config: &AppConfig,
    ) -> Result<Option<(String, String)>, AppError> {
        self.repo
            .find_active_by_aliases(&aliases_for(kind, config))
            .await
            .map_err(map_repo_error)
    }

    /// 三个功能槽位的当前状态（对话 / 向量化 / 联网搜索恒定返回三条）。
    ///
    /// 从运行配置（`LLM_BASE_URL` / `AI_BASE_URL` / 豆包别名表）推导期望的供应商名，
    /// 再按运行时同一套别名解析查库，得出该槽位「已配置 / 待填写」。
    pub async fn slots(&self, config: &AppConfig) -> Result<Vec<KeySlot>, AppError> {
        let mut slots = Vec::with_capacity(3);
        for (kind, usage, hint, base_url) in [
            (
                "llm",
                "对话",
                crate::config::provider_label(&config.llm_base_url),
                Some(config.llm_base_url.clone()),
            ),
            (
                "embedding",
                "向量化",
                crate::config::provider_label(&config.ai_base_url),
                Some(config.ai_base_url.clone()),
            ),
            (
                "search",
                "联网搜索",
                SEARCH_PROVIDER_LABEL.to_string(),
                None,
            ),
        ] {
            let found = self
                .repo
                .find_active_by_aliases(&aliases_for(kind, config))
                .await
                .map_err(map_repo_error)?;
            let (provider, masked_key) = match found {
                Some((name, full_key)) => (
                    Some(name),
                    Some(crate::domain::api_key::mask_key(&full_key)),
                ),
                None => (None, None),
            };
            slots.push(KeySlot {
                kind,
                usage,
                provider_hint: hint,
                base_url: base_url.filter(|url| !url.trim().is_empty()),
                has_key: provider.is_some(),
                provider,
                masked_key,
            });
        }
        Ok(slots)
    }

    /// 启动时把环境变量里的密钥**按供应商幂等**补进管理端（已有记录则不动）。
    ///
    /// 与旧版「仅当表为空才导入」不同：这里逐个供应商判断，缺哪个补哪个，
    /// 所以新增一类密钥（如联网搜索）不必清空表，也不会覆盖后台改过的值。
    /// 返回本次补入的条数。
    pub async fn ensure_keys_from_env(&self, config: &AppConfig) -> Result<usize, AppError> {
        let mut seeded = 0;
        for (kind, key, remark) in [
            (
                "embedding",
                config.ai_api_key.trim(),
                "启动时从 AI_API_KEY 自动导入（向量化）",
            ),
            (
                "llm",
                config.llm_api_key.trim(),
                "启动时从 LLM_API_KEY 自动导入（对话）",
            ),
            (
                "search",
                config.doubao_search_api_key.trim(),
                "启动时从 DOUBAO_SEARCH_API_KEY 自动导入（联网搜索，每月 500 次免费）",
            ),
        ] {
            if key.is_empty() {
                continue;
            }
            let aliases = aliases_for(kind, config);
            if self
                .repo
                .find_active_by_aliases(&aliases)
                .await
                .map_err(map_repo_error)?
                .is_some()
            {
                continue;
            }
            let provider = match kind {
                "search" => SEARCH_PROVIDER_LABEL.to_string(),
                "llm" => crate::config::provider_label(&config.llm_base_url),
                _ => crate::config::provider_label(&config.ai_base_url),
            };
            let cmd = NewApiKey {
                provider,
                full_key: key.to_string(),
                remark: Some(remark.to_string()),
            };
            self.repo.create(&cmd).await.map_err(map_repo_error)?;
            seeded += 1;
        }
        Ok(seeded)
    }
}

/// 用途标签：标注每个 Key 在运行时实际参与的链路（对话 / 向量化 / 联网搜索）。
///
/// 判定规则与 `key_for_kind` 的运行时解析**完全一致**（供应商别名精确匹配），
/// 保证「界面上标注的用途」就真的会拿它干什么；别名都对不上时退回扫描备注
/// （env 自动导入的备注自带用途说明）；仍未命中则返回空，前端显示「未参与调用」。
pub fn usage_labels(provider: &str, remark: Option<&str>, config: &AppConfig) -> Vec<&'static str> {
    let provider = provider.trim();
    let mut labels: Vec<&'static str> = Vec::new();
    // 别名命中（与运行时同一套规则）
    if crate::config::provider_aliases(&config.llm_base_url)
        .iter()
        .any(|alias| alias == provider)
    {
        labels.push("对话");
    }
    if crate::config::provider_aliases(&config.ai_base_url)
        .iter()
        .any(|alias| alias == provider)
    {
        labels.push("向量化");
    }
    if SEARCH_PROVIDER_ALIASES.contains(&provider) {
        labels.push("联网搜索");
    }
    // 备注兜底（env 自动导入与手填备注里的用途关键词）
    if labels.is_empty()
        && let Some(text) = remark
    {
        let text = text.trim();
        for (keyword, label) in [
            ("对话", "对话"),
            ("向量化", "向量化"),
            ("联网搜索", "联网搜索"),
        ] {
            if text.contains(keyword) {
                labels.push(label);
            }
        }
    }
    labels
}

/// 运行时密钥类别 → 管理端可能使用的供应商名。
///
/// 对话/向量化按当前 `base_url` 推导（`DeepSeek` / `硅基流动` 等 + 小写 + 域名），
/// 联网搜索用固定别名表（火山豆包的各种写法）。
fn aliases_for(kind: &str, config: &AppConfig) -> Vec<String> {
    match kind {
        "llm" => crate::config::provider_aliases(&config.llm_base_url),
        "embedding" => crate::config::provider_aliases(&config.ai_base_url),
        _ => SEARCH_PROVIDER_ALIASES
            .iter()
            .map(|alias| alias.to_string())
            .collect(),
    }
}

/// 金额保留两位小数，避免浮点差值产生 `0.000000001` 这样的噪声。
fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
/// 供 handler 复用管理员校验（如内网令牌信息这类只读查询）。
pub fn ensure_admin(actor: &CurrentUser) -> Result<(), AppError> {
    require_admin(actor)
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "api key operation denied");
        Err(AppError::forbidden("仅管理员可管理 API Key"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("API Key 冲突"),
        RepoError::NotFound => AppError::not_found("API Key 不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "api key database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_with(llm: &str, embedding: &str) -> AppConfig {
        let pairs = [
            ("DATABASE_URL", "postgres://demo:demo@localhost:5432/demo"),
            ("LLM_BASE_URL", llm),
            ("AI_BASE_URL", embedding),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()));
        AppConfig::from_vars(|key| {
            pairs
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
        })
        .unwrap()
    }

    #[test]
    fn usage_labels_match_runtime_aliases() {
        let config = config_with(
            "https://api.deepseek.com/v1",
            "https://api.siliconflow.cn/v1",
        );
        assert_eq!(usage_labels("DeepSeek", None, &config), vec!["对话"]);
        // 小写写法同样命中（别名集合里包含小写形式）
        assert_eq!(usage_labels("deepseek", None, &config), vec!["对话"]);
        assert_eq!(usage_labels("硅基流动", None, &config), vec!["向量化"]);
        assert_eq!(usage_labels("火山豆包", None, &config), vec!["联网搜索"]);
    }

    #[test]
    fn usage_labels_one_key_can_serve_multiple_kinds() {
        let config = config_with(
            "https://api.siliconflow.cn/v1",
            "https://api.siliconflow.cn/v1",
        );
        assert_eq!(
            usage_labels("硅基流动", None, &config),
            vec!["对话", "向量化"]
        );
    }

    #[test]
    fn usage_labels_fall_back_to_remark_keywords() {
        let config = config_with(
            "https://api.deepseek.com/v1",
            "https://api.siliconflow.cn/v1",
        );
        // 用户手填的供应商名与运行配置对不上，但备注写明了用途
        assert_eq!(
            usage_labels(
                "我的DeepSeek中转",
                Some("启动时从 LLM_API_KEY 自动导入（对话）"),
                &config
            ),
            vec!["对话"]
        );
        assert_eq!(
            usage_labels("随便写的名字", Some("联网搜索专用"), &config),
            vec!["联网搜索"]
        );
    }

    #[test]
    fn usage_labels_empty_when_nothing_matches() {
        let config = config_with(
            "https://api.deepseek.com/v1",
            "https://api.siliconflow.cn/v1",
        );
        assert!(usage_labels("智谱", None, &config).is_empty());
        assert!(usage_labels("智谱", Some("个人申请的备用 key"), &config).is_empty());
    }
}

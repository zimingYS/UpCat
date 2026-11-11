//! 运行时密钥解析：**管理端为准，环境变量兜底**。
//!
//! 为什么需要它：`api_keys` 表是后台唯一能改密钥的入口，但业务调用方
//! （向量化客户端、Python 侧模型调用）启动时读的是环境变量。两边不打通就会出现
//! 「后台改了 key，列表和余额都在变，实际调用还在用旧值」这种最难排查的状态。
//!
//! 这里把「用哪个 key」收成一个带 TTL 缓存的小对象：
//!
//! 1. 先查管理端（按供应商别名完全匹配）；查不到 → 用环境变量；
//! 2. 结果缓存 `TTL`，既让后台改动近实时生效，又不会每次调用都打一次数据库；
//! 3. 数据库不可用时**不阻塞**调用，直接回退环境变量并发一条 warn。
//!
//! 安全边界：明文只出现在本进程内存与请求头里，`Debug` 输出永远 `<redacted>`。

use std::sync::{Arc, RwLock};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::domain::api_key::ApiKeyRepo;

/// 管理端改动生效的延迟上限（TTL 兜底；正常路径由 `invalidate` 立即失效）。
const DEFAULT_TTL: Duration = Duration::from_secs(60);

/// 全局密钥版本号：管理端每次新增 / 修改 / 删除密钥都 +1，
/// 所有 `RuntimeKey` 实例据此**立即**丢弃缓存，不用等 TTL 过期。
static KEY_EPOCH: AtomicU64 = AtomicU64::new(0);

/// 通知全进程：管理端密钥变了，下一次取用时重新回查。
pub fn invalidate() {
    KEY_EPOCH.fetch_add(1, Ordering::SeqCst);
}

fn current_epoch() -> u64 {
    KEY_EPOCH.load(Ordering::SeqCst)
}

pub struct RuntimeKey {
    env_key: String,
    repo: Option<Arc<dyn ApiKeyRepo>>,
    aliases: Vec<String>,
    ttl: Duration,
    /// `(取用时间, 取用时的密钥版本, 解析结果)`；结果为空串表示「哪儿都没配」。
    cache: RwLock<Option<(Instant, u64, String)>>,
}

impl std::fmt::Debug for RuntimeKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeKey")
            .field("env_key", &"<redacted>")
            .field("aliases", &self.aliases)
            .field("ttl_seconds", &self.ttl.as_secs())
            .finish()
    }
}

impl RuntimeKey {
    pub fn new(env_key: String, repo: Option<Arc<dyn ApiKeyRepo>>, aliases: Vec<String>) -> Self {
        Self {
            env_key,
            repo,
            aliases,
            ttl: DEFAULT_TTL,
            cache: RwLock::new(None),
        }
    }

    /// 只有环境变量（没有管理端仓库时使用，如单测）。
    pub fn env_only(env_key: String) -> Self {
        Self::new(env_key, None, Vec::new())
    }

    /// 环境变量是否配了值——只用于「功能是否启用」这类**同步**判断。
    ///
    /// 之所以不把管理端也算进来：判断发生在构造函数与能力开关里，不能 await。
    /// 真正的取值一律走 [`RuntimeKey::get`]。
    pub fn env_configured(&self) -> bool {
        !self.env_key.trim().is_empty()
    }

    fn cached(&self) -> Option<String> {
        // 注意：作用域内释放读锁——guard 不是 Send，不能跨越 await 持有。
        let epoch = current_epoch();
        let guard = self.cache.read().ok()?;
        match guard.as_ref() {
            // 版本不一致说明管理端刚改过密钥：视为未命中，强制回查。
            Some((at, cached_epoch, key)) if at.elapsed() < self.ttl && *cached_epoch == epoch => {
                Some(key.clone())
            }
            _ => None,
        }
    }

    /// 取当前生效的密钥；空串表示未配置。
    pub async fn get(&self) -> String {
        if let Some(key) = self.cached() {
            return key;
        }

        let mut key = String::new();
        if let Some(repo) = &self.repo {
            if !self.aliases.is_empty() {
                match repo.find_active_by_aliases(&self.aliases).await {
                    Ok(Some((_, found))) => key = found,
                    Ok(None) => {}
                    Err(err) => {
                        tracing::warn!(error = ?err, "读取管理端密钥失败，本次回退环境变量")
                    }
                }
            }
        }
        if key.trim().is_empty() {
            // 顺手 trim：compose / .env 里多打一个空格不该让密钥变成无效值。
            key = self.env_key.trim().to_string();
        }

        if let Ok(mut guard) = self.cache.write() {
            *guard = Some((Instant::now(), current_epoch(), key.clone()));
        }
        key
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn falls_back_to_env_without_repo() {
        let key = RuntimeKey::env_only("sk-env".to_string());
        assert_eq!(key.get().await, "sk-env");
        assert!(key.env_configured());
    }

    #[tokio::test]
    async fn empty_env_reports_not_configured() {
        let key = RuntimeKey::env_only("  ".to_string());
        assert_eq!(key.get().await, "");
        assert!(!key.env_configured());
    }

    #[tokio::test]
    async fn invalidate_drops_cache_immediately() {
        let key = RuntimeKey::env_only("sk-env".to_string());
        assert_eq!(key.get().await, "sk-env");
        assert!(key.cached().is_some(), "首次取值后应命中缓存");

        // 管理端改了密钥 → 版本号 +1 → 缓存立刻失效，不等 TTL
        super::invalidate();
        assert!(key.cached().is_none(), "版本变化后缓存必须立即失效");
        assert_eq!(key.get().await, "sk-env");
    }
}

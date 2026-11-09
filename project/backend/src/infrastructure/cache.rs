//! Redis 热点缓存（可选依赖，可降级）。
//!
//! 设计原则：
//! - **不可用即跳过**：`REDIS_URL` 未配置或连不上时所有读写直接返回 `None`/`()`，
//!   业务照常走数据库；缓存故障不得变成业务故障。
//! - **懒连接**：首次使用时才建连（`tokio::sync::OnceCell`），因此 `AppState` 构造保持同步、
//!   启动不被 Redis 拖慢；连接失败后本进程内不再重试（避免每个请求都等超时）。
//! - **只缓存只读聚合**：大盘、职位分面这类「多表聚合、短时间可容忍陈旧」的结果才进缓存，
//!   登录、投递、审核等主流程不做缓存。
//! - **写操作显式失效**：TTL 只是兜底；账号/职位变更后主动 `del`，避免「改完还是旧数字」。

use std::sync::Arc;
use std::time::Duration;

use redis::AsyncCommands;
use redis::aio::ConnectionManager;
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::sync::OnceCell;
use tracing::{info, warn};

/// 统一前缀，避免与其他应用共享同一个 Redis 实例时键冲突。
const KEY_PREFIX: &str = "upcat:";

/// 大盘聚合缓存键。
pub const KEY_ADMIN_OVERVIEW: &str = "admin:overview:v1";
/// 职位分面缓存键。
pub const KEY_JOB_FACETS: &str = "jobs:facets:v1";

/// 统一前缀（管理端缓存页扫描/清理时使用，禁止越界删除其他应用的键）。
pub const CACHE_PREFIX: &str = KEY_PREFIX;

/// 缓存键快照（管理端缓存管理页展示）。
#[derive(Debug, Clone)]
pub struct CacheKeyInfo {
    /// 完整键名（含 `upcat:` 前缀）
    pub key: String,
    /// 剩余存活秒数；`-1` 表示无过期时间
    pub ttl: i64,
    /// 值字节数
    pub bytes: i64,
}

struct CacheInner {
    url: String,
    ttl_seconds: u64,
    /// 懒连接：`None` 表示未配置或连接失败（本进程内保持降级）。
    conn: OnceCell<Option<ConnectionManager>>,
}

#[derive(Clone)]
pub struct RedisCache {
    inner: Arc<CacheInner>,
}

impl RedisCache {
    /// 同步构造；真正建连推迟到第一次读写。
    pub fn new(url: impl Into<String>, ttl_seconds: u64) -> Self {
        Self {
            inner: Arc::new(CacheInner {
                url: url.into(),
                ttl_seconds,
                conn: OnceCell::new(),
            }),
        }
    }

    /// 显式降级实例（测试或确认不需要缓存的场景）。
    pub fn disabled() -> Self {
        Self::new("", 0)
    }

    async fn conn(&self) -> Option<ConnectionManager> {
        if self.inner.url.trim().is_empty() {
            return None;
        }
        self.inner
            .conn
            .get_or_init(|| async {
                match redis::Client::open(self.inner.url.as_str()) {
                    Ok(client) => match ConnectionManager::new(client).await {
                        Ok(conn) => {
                            info!(ttl_seconds = self.inner.ttl_seconds, "Redis 热点缓存已启用");
                            Some(conn)
                        }
                        Err(err) => {
                            warn!(error = %err, "Redis 连接失败，热点缓存降级为直连数据库");
                            None
                        }
                    },
                    Err(err) => {
                        warn!(error = %err, "REDIS_URL 非法，热点缓存降级为直连数据库");
                        None
                    }
                }
            })
            .await
            .clone()
    }

    /// 是否已配置（不代表可用；可用性由 `ping` 判断）。
    pub fn configured(&self) -> bool {
        !self.inner.url.trim().is_empty()
    }

    pub fn ttl_seconds(&self) -> u64 {
        self.inner.ttl_seconds
    }

    /// 读 JSON；未命中/反序列化失败/连接异常一律返回 `None`（回源数据库）。
    pub async fn get_json<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let mut conn = self.conn().await?;
        let raw: Option<String> = redis::cmd("GET")
            .arg(format!("{KEY_PREFIX}{key}"))
            .query_async(&mut conn)
            .await
            .ok()?;
        match raw {
            None => None,
            Some(raw) => match serde_json::from_str(&raw) {
                Ok(value) => Some(value),
                Err(err) => {
                    warn!(key, error = %err, "缓存反序列化失败，忽略并回源");
                    None
                }
            },
        }
    }

    /// 写 JSON（带 TTL）。失败只记 warn，不影响响应。
    pub async fn set_json<T: Serialize>(&self, key: &str, value: &T) {
        let Some(mut conn) = self.conn().await else {
            return;
        };
        let Ok(payload) = serde_json::to_string(value) else {
            warn!(key, "缓存序列化失败，跳过写入");
            return;
        };
        let ttl = self.inner.ttl_seconds.max(1);
        let result: redis::RedisResult<()> = conn
            .set_ex(format!("{KEY_PREFIX}{key}"), payload, ttl)
            .await;
        if let Err(err) = result {
            warn!(key, error = %err, "缓存写入失败，忽略");
        }
    }

    /// 主动失效（写操作后调用）。
    pub async fn del(&self, keys: &[&str]) {
        let Some(mut conn) = self.conn().await else {
            return;
        };
        let full: Vec<String> = keys.iter().map(|k| format!("{KEY_PREFIX}{k}")).collect();
        let result: redis::RedisResult<()> = conn.del(full).await;
        if let Err(err) = result {
            warn!(?keys, error = %err, "缓存失效失败，等待 TTL 过期");
        }
    }

    /// 健康检查：`None` 未配置，`Some(false)` 已配置但 ping 不通。
    pub async fn ping(&self) -> Option<bool> {
        let mut conn = self.conn().await?;
        let pong: redis::RedisResult<String> = redis::cmd("PING").query_async(&mut conn).await;
        Some(pong.map(|p| p == "PONG").unwrap_or(false))
    }

    /// 带超时的探测（健康接口用，避免 Redis 卡住时拖住探针）。
    pub async fn ping_with_timeout(&self, timeout: Duration) -> Option<bool> {
        match tokio::time::timeout(timeout, self.ping()).await {
            Ok(result) => result,
            Err(_) => Some(false),
        }
    }

    /// 按模式扫描缓存键（`SCAN` 游标遍历，不用 `KEYS` 阻塞实例）。
    ///
    /// `pattern` 必须带统一前缀（由调用方用 [`CACHE_PREFIX`] 拼接），
    /// `limit` 限制返回条数，避免一次拉爆大实例。
    pub async fn scan(&self, pattern: &str, limit: usize) -> Vec<CacheKeyInfo> {
        if !pattern.starts_with(KEY_PREFIX) {
            warn!(pattern, "拒绝扫描非本应用前缀的键");
            return Vec::new();
        }
        let Some(mut conn) = self.conn().await else {
            return Vec::new();
        };
        let mut cursor: u64 = 0;
        let mut out = Vec::new();
        loop {
            let page: redis::RedisResult<(u64, Vec<String>)> = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(pattern)
                .arg("COUNT")
                .arg(200)
                .query_async(&mut conn)
                .await;
            let Ok((next, keys)) = page else {
                // 扫描失败不抛错：管理页展示「当前可见的键」比整页报错更有用。
                return out;
            };
            for key in keys {
                if out.len() >= limit {
                    return out;
                }
                let ttl: i64 = redis::cmd("TTL")
                    .arg(&key)
                    .query_async(&mut conn)
                    .await
                    .unwrap_or(-1);
                let bytes: i64 = redis::cmd("STRLEN")
                    .arg(&key)
                    .query_async(&mut conn)
                    .await
                    .unwrap_or(0);
                out.push(CacheKeyInfo { key, ttl, bytes });
            }
            cursor = next;
            if cursor == 0 {
                return out;
            }
        }
    }

    /// 按模式批量删除，返回删除条数。
    ///
    /// 只允许本应用前缀：缓存页的「清空」按钮不应有能力删掉同实例上其他业务的数据。
    pub async fn purge(&self, pattern: &str, limit: usize) -> u64 {
        if !pattern.starts_with(KEY_PREFIX) {
            warn!(pattern, "拒绝清理非本应用前缀的键");
            return 0;
        }
        let Some(mut conn) = self.conn().await else {
            return 0;
        };
        let mut cursor: u64 = 0;
        let mut deleted: u64 = 0;
        loop {
            let page: redis::RedisResult<(u64, Vec<String>)> = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(pattern)
                .arg("COUNT")
                .arg(200)
                .query_async(&mut conn)
                .await;
            let Ok((next, keys)) = page else {
                return deleted;
            };
            if !keys.is_empty() {
                let removed: redis::RedisResult<u64> = conn.del(keys).await;
                match removed {
                    Ok(n) => deleted += n,
                    Err(err) => {
                        warn!(error = %err, "缓存清理失败");
                        return deleted;
                    }
                }
            }
            if deleted as usize >= limit {
                return deleted;
            }
            cursor = next;
            if cursor == 0 {
                return deleted;
            }
        }
    }

    /// Redis 服务端版本（`INFO server` 解析），用于系统信息展示。
    pub async fn server_version(&self) -> Option<String> {
        let mut conn = self.conn().await?;
        let info: String = redis::cmd("INFO")
            .arg("server")
            .query_async(&mut conn)
            .await
            .ok()?;
        info.lines()
            .find_map(|line| line.strip_prefix("redis_version:"))
            .map(|v| v.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_url_means_disabled() {
        let cache = RedisCache::new("", 60);
        assert!(!cache.configured());
        assert_eq!(cache.ttl_seconds(), 60);
    }

    #[tokio::test]
    async fn disabled_cache_reads_and_writes_are_noops() {
        let cache = RedisCache::disabled();
        assert!(cache.get_json::<String>("any").await.is_none());
        cache.set_json("any", &"value".to_string()).await;
        cache.del(&["any"]).await;
        assert_eq!(cache.ping().await, None);
    }
}

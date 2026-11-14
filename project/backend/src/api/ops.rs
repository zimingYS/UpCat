//! 平台运维 HTTP handler：服务健康、缓存管理、系统信息（仅管理员）。
//!
//! 路由：
//! - `GET    /admin/health`       六个探针（Rust / PostgreSQL / Redis / Embedding / AI 服务 / 模型上游）并发探测 + 延迟
//! - `GET    /admin/cache/keys`   扫描本应用缓存键（前缀 `upcat:`），返回 TTL 与体积
//! - `DELETE /admin/cache/keys`   按模式清理缓存键
//! - `GET    /admin/system/info`  版本 / 运行时长 / 数据库与 Redis 版本 / 在线连接数
//!
//! 设计要点：
//! - 探针**逐个超时**（800~1500ms）且并发执行，任何一个下游卡住都不拖死状态页；
//! - 缓存扫描与清理只允许 `upcat:` 前缀，杜绝误删同一 Redis 实例上其他应用的数据；
//! - 健康接口返回 200 + `degraded` 而不是 5xx：下游抖动不应该让整个管理页变成错误页。

use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Extension, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::api::auth_middleware::AuthContext;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::infrastructure::cache::CACHE_PREFIX;
use crate::state::AppState;

/// 探针单项结果。
#[derive(Serialize)]
pub struct ProbeDto {
    pub name: String,
    /// `ok` / `degraded` / `down` / `disabled`
    pub status: String,
    /// 探测耗时（毫秒）；未探测时为 null
    pub latency_ms: Option<u64>,
    /// 面向运维的一句话说明
    pub detail: String,
}

#[derive(Serialize)]
pub struct AdminHealthDto {
    /// 整体状态：任一 `down` → `degraded`；有 `disabled` 但无 `down` → `ok`
    pub status: String,
    pub probes: Vec<ProbeDto>,
    pub checked_at: DateTime<Utc>,
}

fn probe(name: &str, status: &str, latency_ms: Option<u64>, detail: impl Into<String>) -> ProbeDto {
    ProbeDto {
        name: name.to_string(),
        status: status.to_string(),
        latency_ms,
        detail: detail.into(),
    }
}

/// 数据库探针：`SELECT 1`，1.5s 超时。
async fn probe_database(state: &AppState) -> ProbeDto {
    let Some(pool) = state.db.clone() else {
        return probe("postgresql", "disabled", None, "未配置 DATABASE_URL");
    };
    let begin = Instant::now();
    let result = tokio::time::timeout(
        Duration::from_millis(1500),
        sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&pool),
    )
    .await;
    let elapsed = begin.elapsed().as_millis() as u64;
    match result {
        Ok(Ok(_)) => probe("postgresql", "ok", Some(elapsed), "连接正常"),
        Ok(Err(err)) => probe(
            "postgresql",
            "down",
            Some(elapsed),
            format!("查询失败：{err}"),
        ),
        Err(_) => probe("postgresql", "down", Some(elapsed), "探测超时（>1500ms）"),
    }
}

/// Redis 探针：`PING`，800ms 超时。
async fn probe_cache(state: &AppState) -> ProbeDto {
    let begin = Instant::now();
    let result = state
        .cache
        .ping_with_timeout(Duration::from_millis(800))
        .await;
    let elapsed = begin.elapsed().as_millis() as u64;
    match result {
        None => probe("redis", "disabled", None, "未配置 REDIS_URL，缓存已降级"),
        Some(true) => probe("redis", "ok", Some(elapsed), "连接正常"),
        Some(false) => probe("redis", "down", Some(elapsed), "PING 失败或超时"),
    }
}

/// 模型上游探针：模型密钥由 Python AI 服务持有，Rust 不直连上游，
/// 所以这里读 AI 服务 `/health` 的 `llm_configured` / `model` 判断「模型是否就位」。
/// （不再探 `AI_BASE_URL/health`：多数 OpenAI 兼容网关没有这个端点，只会得到误导性的 down。）
async fn probe_model_api(state: &AppState) -> ProbeDto {
    let base = state
        .config
        .ai_service_url
        .trim()
        .trim_end_matches('/')
        .to_string();
    if base.is_empty() {
        return probe(
            "ai_engine",
            "disabled",
            None,
            "未配置 AI_SERVICE_URL，无模型上游",
        );
    }
    let begin = Instant::now();
    let result = tokio::time::timeout(
        Duration::from_millis(1200),
        reqwest::Client::new().get(format!("{base}/health")).send(),
    )
    .await;
    let elapsed = begin.elapsed().as_millis() as u64;
    match result {
        Ok(Ok(resp)) if resp.status().is_success() => {
            let body = resp
                .json::<serde_json::Value>()
                .await
                .unwrap_or(serde_json::Value::Null);
            let configured = body
                .get("llm_configured")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let model = body.get("model").and_then(|v| v.as_str()).unwrap_or("—");
            if configured {
                probe(
                    "ai_engine",
                    "ok",
                    Some(elapsed),
                    format!("模型已就位（{model}）"),
                )
            } else {
                probe(
                    "ai_engine",
                    "disabled",
                    Some(elapsed),
                    "AI 服务未配置 LLM_API_KEY，对话只回提示",
                )
            }
        }
        Ok(Ok(resp)) => probe(
            "ai_engine",
            "down",
            Some(elapsed),
            format!("AI 服务健康检查返回 HTTP {}", resp.status().as_u16()),
        ),
        Ok(Err(err)) => probe(
            "ai_engine",
            "down",
            Some(elapsed),
            format!("无法读取 AI 服务状态：{err}"),
        ),
        Err(_) => probe("ai_engine", "down", Some(elapsed), "探测超时（>1200ms）"),
    }
}

/// Python AI 服务探针：`GET {AI_SERVICE_URL}/health`，1s 超时。
/// 未配置 `AI_SERVICE_URL` 时标记 disabled——对话接口会直接回"引擎未配置"，不算故障。
async fn probe_ai_service(state: &AppState) -> ProbeDto {
    let base = state
        .config
        .ai_service_url
        .trim()
        .trim_end_matches('/')
        .to_string();
    if base.is_empty() {
        return probe(
            "ai_service",
            "disabled",
            None,
            "未配置 AI_SERVICE_URL，对话走降级提示",
        );
    }
    let begin = Instant::now();
    let result = tokio::time::timeout(
        Duration::from_millis(1000),
        reqwest::Client::new().get(format!("{base}/health")).send(),
    )
    .await;
    let elapsed = begin.elapsed().as_millis() as u64;
    match result {
        Ok(Ok(resp)) if resp.status().is_success() => {
            probe("ai_service", "ok", Some(elapsed), "Python AI 服务正常")
        }
        Ok(Ok(resp)) => probe(
            "ai_service",
            "down",
            Some(elapsed),
            format!("健康检查返回 HTTP {}", resp.status().as_u16()),
        ),
        Ok(Err(err)) => probe(
            "ai_service",
            "down",
            Some(elapsed),
            format!("连接失败：{err}"),
        ),
        Err(_) => probe("ai_service", "down", Some(elapsed), "探测超时（>1000ms）"),
    }
}

/// Embedding 探针：未配置密钥时直接标记 disabled（不发真实请求，避免无谓计费）。
async fn probe_embedding(state: &AppState) -> ProbeDto {
    if !state.config.ai_configured() {
        return probe(
            "embedding",
            "disabled",
            None,
            "未配置 AI_BASE_URL / AI_API_KEY，检索走关键词兜底",
        );
    }
    probe(
        "embedding",
        "ok",
        None,
        format!(
            "已配置（{} · {} 维）",
            state.config.ai_embedding_model, state.config.ai_embedding_dimensions
        ),
    )
}

/// `GET /admin/health`
pub async fn admin_health(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<AdminHealthDto>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;
    let (database, cache, ai_service, model_api, embedding) = tokio::join!(
        probe_database(&state),
        probe_cache(&state),
        probe_ai_service(&state),
        probe_model_api(&state),
        probe_embedding(&state)
    );
    // Rust 进程自身：能执行到这里即为 ok。
    let uptime_seconds = (Utc::now() - state.started_at).num_seconds().max(0) as u64;
    let rust = probe(
        "rust_api",
        "ok",
        Some(0),
        format!("v{} · 运行 {}s", env!("CARGO_PKG_VERSION"), uptime_seconds),
    );

    let probes = vec![rust, database, cache, embedding, ai_service, model_api];
    let status = if probes.iter().any(|p| p.status == "down") {
        "degraded"
    } else {
        "ok"
    };
    Ok(Json(ApiResponse::ok(
        AdminHealthDto {
            status: status.to_string(),
            probes,
            checked_at: Utc::now(),
        },
        &request_id,
        "请求成功",
    )))
}

// ---- 缓存管理 ----

#[derive(Deserialize)]
pub struct CacheQuery {
    /// 键模式，必须以 `upcat:` 开头；缺省 `upcat:*`
    pub pattern: Option<String>,
    /// 最多返回按键数（1-500）
    pub limit: Option<usize>,
}

#[derive(Serialize)]
pub struct CacheKeyDto {
    pub key: String,
    pub ttl: i64,
    pub bytes: i64,
}

#[derive(Serialize)]
pub struct CacheGroupDto {
    /// 键的第二段（如 `admin` / `jobs`），用于聚合展示
    pub group: String,
    pub count: i64,
    pub bytes: i64,
}

#[derive(Serialize)]
pub struct CacheKeysDto {
    pub pattern: String,
    pub items: Vec<CacheKeyDto>,
    pub groups: Vec<CacheGroupDto>,
    pub total_bytes: i64,
    /// 缓存是否可用；`false` 时 items 为空属于正常降级
    pub cache_available: bool,
}

/// 归一化模式：只允许本应用前缀，杜绝 `*` 全库扫描。
fn normalize_pattern(raw: Option<String>) -> Result<String, AppError> {
    let pattern = raw.unwrap_or_else(|| format!("{CACHE_PREFIX}*"));
    let pattern = pattern.trim();
    if !pattern.starts_with(CACHE_PREFIX) {
        return Err(AppError::validation(format!(
            "只允许扫描本应用缓存（前缀 {CACHE_PREFIX}）"
        )));
    }
    if pattern.contains(' ') {
        return Err(AppError::validation("缓存模式不能包含空格"));
    }
    Ok(pattern.to_string())
}

/// `GET /admin/cache/keys`
pub async fn list_cache_keys(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<CacheQuery>,
) -> Result<Json<ApiResponse<CacheKeysDto>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;
    let pattern = normalize_pattern(query.pattern).map_err(|e| e.into_api(request_id.clone()))?;
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    let keys = state.cache.scan(&pattern, limit).await;

    let mut groups: std::collections::BTreeMap<String, (i64, i64)> = Default::default();
    let mut total_bytes = 0i64;
    let mut items = Vec::with_capacity(keys.len());
    for info in keys {
        total_bytes += info.bytes;
        let group = info
            .key
            .strip_prefix(CACHE_PREFIX)
            .and_then(|rest| rest.split(':').next())
            .unwrap_or("other")
            .to_string();
        let entry = groups.entry(group).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += info.bytes;
        items.push(CacheKeyDto {
            key: info.key,
            ttl: info.ttl,
            bytes: info.bytes,
        });
    }

    Ok(Json(ApiResponse::ok(
        CacheKeysDto {
            pattern,
            items,
            groups: groups
                .into_iter()
                .map(|(group, (count, bytes))| CacheGroupDto {
                    group,
                    count,
                    bytes,
                })
                .collect(),
            total_bytes,
            cache_available: state.cache.configured(),
        },
        &request_id,
        "请求成功",
    )))
}

#[derive(Serialize)]
pub struct PurgeResultDto {
    pub pattern: String,
    pub deleted: u64,
}

/// `DELETE /admin/cache/keys`：按模式清理。返回实际删除条数。
pub async fn purge_cache_keys(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<CacheQuery>,
) -> Result<Json<ApiResponse<PurgeResultDto>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;
    let pattern = normalize_pattern(query.pattern).map_err(|e| e.into_api(request_id.clone()))?;
    // 清空整个应用前缀属于可接受的管理动作，但一次最多删 5000 个键，防止误操作打满实例。
    let deleted = state.cache.purge(&pattern, 5000).await;
    tracing::info!(actor = %context.user.username, pattern, deleted, "管理员清理缓存");
    Ok(Json(ApiResponse::ok(
        PurgeResultDto { pattern, deleted },
        &request_id,
        "缓存已清理",
    )))
}

// ---- 系统信息 ----

#[derive(Serialize)]
pub struct SystemInfoDto {
    pub service: String,
    pub version: String,
    pub env: String,
    pub started_at: DateTime<Utc>,
    pub uptime_seconds: u64,
    pub pid: u32,
    /// PostgreSQL 版本（取 `server_version`）
    pub database_version: Option<String>,
    /// Redis 版本
    pub redis_version: Option<String>,
    /// 当前 WebSocket 通知订阅数
    pub ws_subscribers: usize,
    pub cache_enabled: bool,
    pub cache_ttl_seconds: u64,
    pub ai_configured: bool,
    pub ai_provider: String,
    pub ai_chat_model: String,
    pub ai_embedding_model: String,
    /// 入库 worker 是否随进程启动
    pub ingestion_worker_enabled: bool,
}

/// `GET /admin/system/info`
pub async fn system_info(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<SystemInfoDto>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;

    let database_version = match state.db.clone() {
        Some(pool) => sqlx::query_scalar::<_, String>("SELECT current_setting('server_version')")
            .fetch_one(&pool)
            .await
            .ok(),
        None => None,
    };
    let redis_version = state.cache.server_version().await;
    let uptime_seconds = (Utc::now() - state.started_at).num_seconds().max(0) as u64;

    Ok(Json(ApiResponse::ok(
        SystemInfoDto {
            service: "campuslife-backend".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            env: state.config.app_env.clone(),
            started_at: state.started_at,
            uptime_seconds,
            pid: std::process::id(),
            database_version,
            redis_version,
            ws_subscribers: state.hub.subscriber_count(),
            cache_enabled: state.cache.configured(),
            cache_ttl_seconds: state.cache.ttl_seconds(),
            ai_configured: state.config.ai_configured(),
            ai_provider: state.config.ai_provider.clone(),
            ai_chat_model: if state.config.ai_chat_model.is_empty() {
                // Rust 侧未配置 chat 模型名时回退 Python 服务侧的 LLM_MODEL
                state.config.llm_chat_model.clone()
            } else {
                state.config.ai_chat_model.clone()
            },
            ai_embedding_model: state.config.ai_embedding_model.clone(),
            ingestion_worker_enabled: state.config.ingestion_worker_enabled,
        },
        &request_id,
        "请求成功",
    )))
}

pub(crate) fn require_admin(context: &AuthContext) -> Result<(), AppError> {
    if context.user.is_admin() {
        Ok(())
    } else {
        Err(AppError::forbidden("仅管理员可查看平台运维信息"))
    }
}

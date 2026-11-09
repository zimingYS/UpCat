//! 健康检查接口。

use std::time::Duration;

use axum::Json;
use axum::extract::{Extension, State};
use serde::Serialize;

use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct HealthData {
    pub status: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DatabaseHealthData {
    pub status: &'static str,
    pub database: &'static str,
}

/// `GET /api/v1/health`：进程健康检查，不访问数据库。
pub async fn health(Extension(request_id): Extension<RequestId>) -> Json<ApiResponse<HealthData>> {
    Json(ApiResponse::ok(
        HealthData {
            status: "ok",
            version: env!("CARGO_PKG_VERSION"),
        },
        &request_id,
        "服务正常",
    ))
}

/// `GET /api/v1/health/database`：数据库连通性检查，不返回连接信息。
///
/// 无连接池、探测失败或超时统一返回 503 `SERVICE_UNAVAILABLE`，不 panic，
/// 不对外暴露连接串。
pub async fn health_database(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Result<Json<ApiResponse<DatabaseHealthData>>, ApiError> {
    let Some(pool) = state.db.as_ref() else {
        return Err(AppError::service_unavailable("数据库连接池未初始化").into_api(request_id));
    };

    let timeout = Duration::from_secs(state.config.database_connect_timeout_seconds);
    match tokio::time::timeout(timeout, sqlx::query("SELECT 1").fetch_one(pool)).await {
        Ok(Ok(_)) => Ok(Json(ApiResponse::ok(
            DatabaseHealthData {
                status: "ok",
                database: "up",
            },
            &request_id,
            "服务正常",
        ))),
        Ok(Err(err)) => {
            tracing::warn!(error = %err, "database health check failed");
            Err(AppError::service_unavailable("数据库不可用").into_api(request_id))
        }
        Err(_) => {
            tracing::warn!("database health check timed out");
            Err(AppError::service_unavailable("数据库探测超时").into_api(request_id))
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CacheHealthData {
    /// `ok` 表示服务正常；`degraded` 表示 Redis 已配置但不可用（业务仍可直连数据库）。
    pub status: &'static str,
    /// `up` / `down` / `disabled`
    pub cache: &'static str,
    pub configured: bool,
    pub ttl_seconds: u64,
    /// 当前 WebSocket 通知订阅数。
    pub ws_subscribers: usize,
}

/// `GET /api/v1/health/cache`：Redis 热点缓存与实时通道状态。
///
/// 缓存是**可选依赖**：Redis 挂了不返回 5xx（否则探针会误杀容器），
/// 只把 `status` 标成 `degraded` 供监控告警。
pub async fn health_cache(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Json<ApiResponse<CacheHealthData>> {
    let probed = state
        .cache
        .ping_with_timeout(Duration::from_millis(800))
        .await;
    let (cache_state, status) = match probed {
        None => ("disabled", "ok"),
        Some(true) => ("up", "ok"),
        Some(false) => ("down", "degraded"),
    };

    Json(ApiResponse::ok(
        CacheHealthData {
            status,
            cache: cache_state,
            configured: state.cache.configured(),
            ttl_seconds: state.cache.ttl_seconds(),
            ws_subscribers: state.hub.subscriber_count(),
        },
        &request_id,
        "服务正常",
    ))
}

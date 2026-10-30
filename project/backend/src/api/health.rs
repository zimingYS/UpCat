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

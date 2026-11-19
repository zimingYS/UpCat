//! 管理端大盘 API：`GET /api/v1/admin/overview`。
//!
//! 缓存策略在 handler 层：先读 Redis（`admin:overview:v1`），未命中则回源聚合再回填；
//! 账号/职位写操作会主动删该键，避免「改完还是旧数字」。

use axum::Json;
use axum::extract::{Extension, State};

use crate::api::auth_middleware::AuthContext;
use crate::domain::stats::AdminOverview;
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::infrastructure::cache::KEY_ADMIN_OVERVIEW;
use crate::state::AppState;

/// `GET /api/v1/admin/overview`
pub async fn admin_overview(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<AdminOverview>>, ApiError> {
    if let Some(cached) = state
        .cache
        .get_json::<AdminOverview>(KEY_ADMIN_OVERVIEW)
        .await
    {
        return Ok(Json(ApiResponse::ok(cached, &request_id, "请求成功")));
    }

    let overview = state
        .stats
        .overview(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    state.cache.set_json(KEY_ADMIN_OVERVIEW, &overview).await;

    Ok(Json(ApiResponse::ok(overview, &request_id, "请求成功")))
}

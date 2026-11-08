//! 学校列表 HTTP handler（只读，已登录可访问）。

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::error::{ApiError, ApiResponse, RequestId, repo_error_to_app};
use crate::state::AppState;

use axum::extract::Extension;

#[derive(Serialize)]
pub struct SchoolDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Serialize)]
pub struct SchoolListDto {
    pub items: Vec<SchoolDto>,
}

pub async fn list_schools(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<SchoolListDto>>, ApiError> {
    let schools = state
        .schools
        .list_all()
        .await
        .map_err(|e| repo_error_to_app(e, "school").into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        SchoolListDto {
            items: schools
                .into_iter()
                .map(|(id, name)| SchoolDto { id, name })
                .collect(),
        },
        &request_id,
        "请求成功",
    )))
}

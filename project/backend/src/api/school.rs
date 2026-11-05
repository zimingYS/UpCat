//! 学校列表 HTTP handler（只读，已登录可访问）。

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::error::{ApiError, ApiResponse, RequestId};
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
        .map_err(|e| crate::domain::user_manage::map_repo_error(e).into_api(request_id.clone()))?;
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
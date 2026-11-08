//! 标签 HTTP handler：三端读、管理端写。
//!
//! 路由：
//! - `GET /tags`                            已登录可读（非管理员仅返回启用中标签）
//! - `POST /admin/tags`                     管理员新建
//! - `PUT /admin/tags/{id}`                 管理员更新
//! - `DELETE /admin/tags/{id}`              管理员删除
//! - `PUT /admin/institutions/{id}/tags`    管理员覆盖式绑定院校标签

use axum::extract::{Extension, Path, Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::tag::UpsertTag;
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct TagDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub kind: String,
    pub color: String,
    pub sort: i32,
    pub enabled: bool,
    pub remark: Option<String>,
    /// 已关联院校数量（管理端删除前参考）。
    pub usage: i64,
}

#[derive(Deserialize)]
pub struct ListTagQuery {
    #[serde(default)]
    pub include_disabled: bool,
    /// 标签分类过滤：institution_tag / level / article_category；空表示全部。
    pub kind: Option<String>,
}

#[derive(Deserialize)]
pub struct TagBody {
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub sort: Option<i32>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub remark: Option<String>,
}

fn default_enabled() -> bool {
    true
}

impl TagBody {
    fn into_cmd(self) -> UpsertTag {
        UpsertTag {
            name: self.name,
            slug: self.slug,
            kind: self.kind.unwrap_or_else(|| "institution_tag".to_string()),
            color: self.color.unwrap_or_else(|| "#409EFF".to_string()),
            sort: self.sort.unwrap_or(0),
            enabled: self.enabled,
            remark: self.remark,
        }
    }
}

#[derive(Deserialize)]
pub struct SetInstitutionTagsBody {
    #[serde(default)]
    pub tag_ids: Vec<Uuid>,
}

// ---- handler ----

pub async fn list_tags(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ListTagQuery>,
) -> Result<Json<ApiResponse<Vec<TagDto>>>, ApiError> {
    let tags = state
        .tag
        .list(&context.user, query.include_disabled, query.kind.as_deref())
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        tags.into_iter()
            .map(|t| TagDto {
                id: t.id,
                name: t.name,
                slug: t.slug,
                kind: t.kind,
                color: t.color,
                sort: t.sort,
                enabled: t.enabled,
                remark: t.remark,
                usage: t.usage,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

pub async fn create_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<TagBody>,
) -> Result<Json<ApiResponse<Uuid>>, ApiError> {
    let id = state
        .tag
        .create(&context.user, body.into_cmd())
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(id, &request_id, "创建成功")))
}

pub async fn update_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<TagBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .tag
        .update(&context.user, id, body.into_cmd())
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "更新成功")))
}

pub async fn delete_tag(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .tag
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

pub async fn set_institution_tags(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<SetInstitutionTagsBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .tag
        .set_institution_tags(&context.user, id, &body.tag_ids)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "标签已更新")))
}

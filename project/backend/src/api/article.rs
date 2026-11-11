//! 资讯文章 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET    /admin/articles`              列表（关键词 / 状态 / 分类 / 分页）
//! - `GET    /admin/articles/stats`        看板统计
//! - `GET    /admin/articles/{id}`         详情
//! - `POST   /admin/articles`              新建（默认草稿，可 `publish=true` 直接发布）
//! - `PUT    /admin/articles/{id}`         编辑
//! - `DELETE /admin/articles/{id}`         删除
//! - `POST   /admin/articles/{id}/publish` 发布
//! - `POST   /admin/articles/{id}/offline` 下架

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::article::{ArticleFilter, ArticleInput, ArticleRecord};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct ArticleDto {
    pub id: Uuid,
    pub title: String,
    pub summary: String,
    pub content: String,
    pub cover_url: Option<String>,
    pub status: String,
    /// 分类标签 slug（如 guide），未分类为 null
    pub category: Option<String>,
    pub category_name: Option<String>,
    pub author_id: Uuid,
    pub author_name: String,
    /// 阅读量（学生端打开详情 +1）
    pub views_count: i64,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ArticleListDto {
    pub items: Vec<ArticleDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct ArticleStatsDto {
    pub total: i64,
    pub published: i64,
    pub draft: i64,
    pub offline: i64,
    /// 全部文章累计阅读
    pub total_views: i64,
}

#[derive(Deserialize)]
pub struct ArticleListQuery {
    pub keyword: Option<String>,
    pub status: Option<String>,
    /// 分类 slug（article_category）
    pub category: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
pub struct ArticleBody {
    pub title: String,
    #[serde(default)]
    pub summary: Option<String>,
    pub content: String,
    #[serde(default)]
    pub cover_url: Option<String>,
    /// 分类 slug；传空串表示取消分类
    #[serde(default)]
    pub category: Option<String>,
    /// 仅新建时生效：直接发布
    #[serde(default)]
    pub publish: Option<bool>,
}

impl ArticleBody {
    fn into_input(self) -> ArticleInput {
        ArticleInput {
            title: self.title,
            summary: self.summary.unwrap_or_default(),
            content: self.content,
            cover_url: self.cover_url,
            category: self.category,
        }
    }
}

fn to_dto(record: ArticleRecord) -> ArticleDto {
    ArticleDto {
        id: record.id,
        title: record.title,
        summary: record.summary,
        content: record.content,
        cover_url: record.cover_url,
        status: record.status,
        category: record.category,
        category_name: record.category_name,
        author_id: record.author_id,
        author_name: record.author_name,
        views_count: record.views_count,
        published_at: record.published_at,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn page_params(page: Option<u32>, page_size: Option<u32>) -> (u32, u32) {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size.unwrap_or(10).clamp(1, 100);
    (page, page_size)
}

// ---- handler ----

pub async fn list_articles(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ArticleListQuery>,
) -> Result<Json<ApiResponse<ArticleListDto>>, ApiError> {
    let (page, page_size) = page_params(query.page, query.page_size);
    let filter = ArticleFilter {
        keyword: query.keyword.filter(|k| !k.trim().is_empty()),
        status: query.status.filter(|s| !s.trim().is_empty()),
        category: query.category.filter(|c| !c.trim().is_empty()),
        page,
        page_size,
    };
    let (items, total) = state
        .article
        .list(&context.user, filter, false)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ArticleListDto {
            items: items.into_iter().map(to_dto).collect(),
            total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn article_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<ArticleStatsDto>>, ApiError> {
    let stats = state
        .article
        .stats(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ArticleStatsDto {
            total: stats.total,
            published: stats.published,
            draft: stats.draft,
            offline: stats.offline,
            total_views: stats.total_views,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_article(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ArticleDto>>, ApiError> {
    let record = state
        .article
        .get(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "请求成功",
    )))
}

pub async fn create_article(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<ArticleBody>,
) -> Result<(StatusCode, Json<ApiResponse<ArticleDto>>), ApiError> {
    let publish = body.publish.unwrap_or(false);
    let input = body.into_input();
    let id = state
        .article
        .create(&context.user, input, publish)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let record = state
        .article
        .get(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(
            to_dto(record),
            &request_id,
            "创建成功",
        )),
    ))
}

pub async fn update_article(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<ArticleBody>,
) -> Result<Json<ApiResponse<ArticleDto>>, ApiError> {
    state
        .article
        .update(&context.user, id, body.into_input())
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let record = state
        .article
        .get(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_dto(record),
        &request_id,
        "更新成功",
    )))
}

pub async fn publish_article(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .article
        .change_status(&context.user, id, "published")
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "文章已发布")))
}

pub async fn offline_article(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .article
        .change_status(&context.user, id, "offline")
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "文章已下架")))
}

pub async fn delete_article(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .article
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

// ---- 学生端资讯中心（登录即可读，只出已发布） ----

/// `GET /articles`：已发布文章列表（分类 / 关键词 / 分页），供学生端资讯中心。
pub async fn list_published_articles(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ArticleListQuery>,
) -> Result<Json<ApiResponse<ArticleListDto>>, ApiError> {
    let (page, page_size) = page_params(query.page, query.page_size);
    let filter = ArticleFilter {
        keyword: query.keyword.filter(|k| !k.trim().is_empty()),
        status: Some("published".to_string()),
        category: query.category.filter(|c| !c.trim().is_empty()),
        page,
        page_size,
    };
    let (items, total) = state
        .article
        .list(&context.user, filter, true)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ArticleListDto {
            items: items.into_iter().map(to_dto).collect(),
            total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

/// `POST /articles/{id}/read`：阅读计数 +1（仅已发布文章），返回累计阅读量。
pub async fn record_article_view(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<i64>>, ApiError> {
    let _ = &context;
    let views = state
        .article
        .record_view(id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        views,
        &request_id,
        "阅读记录成功",
    )))
}

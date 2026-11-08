//! 院校专业库 HTTP handler：三端共用。
//!
//! 查询接口对所有已登录用户开放；写接口仅 admin（权限在 application 层校验）。

use axum::extract::{Path, Query, State};
use axum::extract::Extension;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::institution::{InstitutionFilter, UpsertInstitution, UpsertMajor};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

// ---- DTO ----

/// 标签芯片（院校上的标签展示）。
#[derive(Serialize)]
pub struct TagChipDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub color: String,
}

fn to_tag_chip_dtos(chips: Vec<crate::domain::tag::TagChip>) -> Vec<TagChipDto> {
    chips
        .into_iter()
        .map(|t| TagChipDto {
            id: t.id,
            name: t.name,
            slug: t.slug,
            color: t.color,
        })
        .collect()
}

#[derive(Serialize)]
pub struct InstitutionSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: String,
    pub intro: Option<String>,
    pub website: Option<String>,
    pub favorited: bool,
    pub min_rank: Option<i32>,
    pub min_rank_year: Option<i32>,
    pub tags: Vec<TagChipDto>,
}

#[derive(Serialize)]
pub struct InstitutionListDto {
    pub items: Vec<InstitutionSummaryDto>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Serialize)]
pub struct MajorSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub category: Option<String>,
    pub intro: Option<String>,
    pub keywords: Vec<String>,
    pub latest_min_rank: Option<i32>,
    pub latest_year: Option<i32>,
}

#[derive(Serialize)]
pub struct InstitutionDetailDto {
    pub id: Uuid,
    pub name: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: String,
    pub website: Option<String>,
    pub intro: Option<String>,
    pub favorited: bool,
    pub tags: Vec<TagChipDto>,
    pub majors: Vec<MajorSummaryDto>,
}

#[derive(Serialize)]
pub struct AdmissionDto {
    pub id: Uuid,
    pub major_id: Uuid,
    pub year: i32,
    pub exam_type: String,
    pub min_score: Option<i32>,
    pub max_score: Option<i32>,
    pub min_rank: Option<i32>,
    pub max_rank: Option<i32>,
    pub plan_count: Option<i32>,
    pub applied_count: Option<i32>,
}

#[derive(Deserialize)]
pub struct ListInstitutionQuery {
    pub keyword: Option<String>,
    pub province: Option<String>,
    pub level: Option<String>,
    /// 标签筛选（tags.slug，例如 kaoyan / baoyan / liuxue；`all` 或空表示不限）
    pub tag: Option<String>,
    /// 仅看收藏（传 "true" / "1" 启用）
    pub favorite: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Deserialize)]
pub struct InstitutionBody {
    pub name: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: Option<String>,
    pub website: Option<String>,
    pub intro: Option<String>,
}

#[derive(Deserialize)]
pub struct MajorBody {
    pub institution_id: Uuid,
    pub name: String,
    pub category: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub intro: Option<String>,
}

fn to_summary_dto(s: crate::domain::institution::InstitutionSummary) -> InstitutionSummaryDto {
    InstitutionSummaryDto {
        id: s.id,
        name: s.name,
        province: s.province,
        city: s.city,
        level: s.level,
        intro: s.intro,
        website: s.website,
        favorited: s.favorited,
        min_rank: s.min_rank,
        min_rank_year: s.min_rank_year,
        tags: to_tag_chip_dtos(s.tags),
    }
}

// ---- 查询 handler（登录即可）----

pub async fn list_institutions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ListInstitutionQuery>,
) -> Result<Json<ApiResponse<InstitutionListDto>>, ApiError> {
    let favorite_only = query
        .favorite
        .as_deref()
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(false);
    let filter = InstitutionFilter {
        keyword: query.keyword,
        province: query.province,
        level: query.level,
        tag: query.tag,
        favorite_only,
        page: query.page.unwrap_or(1),
        page_size: query.page_size.unwrap_or(12).min(100),
    };
    let (items, total) = state
        .institution
        .list(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        InstitutionListDto {
            items: items.into_iter().map(to_summary_dto).collect(),
            total,
            page: query.page.unwrap_or(1),
            page_size: query.page_size.unwrap_or(12).min(100),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_institution(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<InstitutionDetailDto>>, ApiError> {
    let detail = state
        .institution
        .detail(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        InstitutionDetailDto {
            id: detail.id,
            name: detail.name,
            province: detail.province,
            city: detail.city,
            level: detail.level,
            website: detail.website,
            intro: detail.intro,
            favorited: detail.favorited,
            tags: to_tag_chip_dtos(detail.tags),
            majors: detail
                .majors
                .into_iter()
                .map(|m| MajorSummaryDto {
                    id: m.id,
                    name: m.name,
                    category: m.category,
                    intro: m.intro,
                    keywords: m.keywords,
                    latest_min_rank: m.latest_min_rank,
                    latest_year: m.latest_year,
                })
                .collect(),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn list_major_admissions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(major_id): Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<AdmissionDto>>>, ApiError> {
    let records = state
        .institution
        .admissions(&context.user, major_id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        records
            .into_iter()
            .map(|r| AdmissionDto {
                id: r.id,
                major_id: r.major_id,
                year: r.year,
                exam_type: r.exam_type,
                min_score: r.min_score,
                max_score: r.max_score,
                min_rank: r.min_rank,
                max_rank: r.max_rank,
                plan_count: r.plan_count,
                applied_count: r.applied_count,
            })
            .collect(),
        &request_id,
        "请求成功",
    )))
}

// ---- 管理端 handler（仅 admin）----

pub async fn create_institution(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<InstitutionBody>,
) -> Result<Json<ApiResponse<Uuid>>, ApiError> {
    let cmd = UpsertInstitution {
        name: body.name.trim().to_string(),
        province: body.province,
        city: body.city,
        level: body.level.unwrap_or_else(|| "undergraduate".to_string()),
        website: body.website,
        intro: body.intro,
    };
    let id = state
        .institution
        .create_institution(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(id, &request_id, "创建成功")))
}

pub async fn update_institution(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<InstitutionBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let cmd = UpsertInstitution {
        name: body.name.trim().to_string(),
        province: body.province,
        city: body.city,
        level: body.level.unwrap_or_else(|| "undergraduate".to_string()),
        website: body.website,
        intro: body.intro,
    };
    state
        .institution
        .update_institution(&context.user, id, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "更新成功")))
}

pub async fn delete_institution(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .institution
        .delete_institution(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

pub async fn create_major(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<MajorBody>,
) -> Result<Json<ApiResponse<Uuid>>, ApiError> {
    let cmd = UpsertMajor {
        institution_id: body.institution_id,
        name: body.name.trim().to_string(),
        category: body.category,
        keywords: body.keywords.unwrap_or_default(),
        intro: body.intro,
    };
    let id = state
        .institution
        .create_major(&context.user, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(id, &request_id, "创建成功")))
}

pub async fn delete_major(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .institution
        .delete_major(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

// ---- 收藏 handler（学生）----

#[derive(Serialize)]
pub struct FavoriteToggleDto {
    pub favorited: bool,
}

pub async fn toggle_favorite(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<FavoriteToggleDto>>, ApiError> {
    let favorited = state
        .institution
        .toggle_favorite(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        FavoriteToggleDto { favorited },
        &request_id,
        "操作成功",
    )))
}

pub async fn list_favorites(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<Vec<InstitutionSummaryDto>>>, ApiError> {
    let items = state
        .institution
        .favorites(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        items.into_iter().map(to_summary_dto).collect(),
        &request_id,
        "请求成功",
    )))
}

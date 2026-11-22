//! 院校专业库 HTTP handler：三端共用。
//!
//! 查询接口对所有已登录用户开放；写接口仅 admin（权限在 application 层校验）。

use axum::Json;
use axum::extract::Extension;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::institution::{
    InstitutionAdminStats, InstitutionFilter, NewAdmission, UpsertInstitution, UpsertMajor,
};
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
    /// 校徽相对路径（NULL = 未设置）。
    pub logo_url: Option<String>,
    pub province: Option<String>,
    pub city: Option<String>,
    pub level: String,
    pub intro: Option<String>,
    pub website: Option<String>,
    pub favorited: bool,
    pub min_rank: Option<i32>,
    pub min_rank_year: Option<i32>,
    pub tags: Vec<TagChipDto>,
    /// 招生专业数（管理端列表列）。
    pub major_count: i64,
    /// 分数线组数（不同年份×升学类型组合）。
    pub line_groups: i64,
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
    /// 学位类型（学硕 / 专硕…）。
    pub degree_type: Option<String>,
    pub intro: Option<String>,
    pub keywords: Vec<String>,
    pub latest_min_rank: Option<i32>,
    pub latest_year: Option<i32>,
    /// 分数线条数。
    pub admission_count: i64,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct InstitutionDetailDto {
    pub id: Uuid,
    pub name: String,
    /// 校徽相对路径（NULL = 未设置）。
    pub logo_url: Option<String>,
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
    pub admitted_count: Option<i32>,
    pub note: Option<String>,
}

/// 管理端页头统计（层次页签计数 + 地区下拉数据源）。
#[derive(Serialize)]
pub struct InstitutionAdminStatsDto {
    pub total: i64,
    pub l985: i64,
    pub l211: i64,
    pub double_first_class: i64,
    pub double_non: i64,
    pub overseas: i64,
    pub provinces: Vec<String>,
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
    /// 分页参数用 u32：负数/非数字在反序列化层直接 400（D-02）。
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
pub struct InstitutionBody {
    pub name: String,
    /// 校徽相对路径（/school-logos/*），可空。
    pub logo_url: Option<String>,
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
    pub degree_type: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub intro: Option<String>,
}

/// 更新专业：不改所属院校。
#[derive(Deserialize)]
pub struct UpdateMajorBody {
    pub name: String,
    pub category: Option<String>,
    pub degree_type: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub intro: Option<String>,
}

/// 分数线整组替换的单行（报录比由 报名/录取 实时计算，不落库）。
#[derive(Deserialize)]
pub struct AdmissionLineBody {
    pub year: i32,
    /// kaoyan / baoyan / liuxue
    pub exam_type: String,
    /// 复试线。
    pub min_score: Option<i32>,
    pub applied_count: Option<i32>,
    pub admitted_count: Option<i32>,
    pub note: Option<String>,
}

fn to_summary_dto(s: crate::domain::institution::InstitutionSummary) -> InstitutionSummaryDto {
    InstitutionSummaryDto {
        id: s.id,
        name: s.name,
        logo_url: s.logo_url,
        province: s.province,
        city: s.city,
        level: s.level,
        intro: s.intro,
        website: s.website,
        favorited: s.favorited,
        min_rank: s.min_rank,
        min_rank_year: s.min_rank_year,
        tags: to_tag_chip_dtos(s.tags),
        major_count: s.major_count,
        line_groups: s.line_groups,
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
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(12).clamp(1, 100);
    let filter = InstitutionFilter {
        keyword: query.keyword,
        province: query.province,
        level: query.level,
        tag: query.tag,
        favorite_only,
        page: i64::from(page),
        page_size: i64::from(page_size),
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
            page: i64::from(page),
            page_size: i64::from(page_size),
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
            logo_url: detail.logo_url,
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
                    degree_type: m.degree_type,
                    intro: m.intro,
                    keywords: m.keywords,
                    latest_min_rank: m.latest_min_rank,
                    latest_year: m.latest_year,
                    admission_count: m.admission_count,
                    updated_at: m.updated_at.map(|t| t.format("%Y-%m-%d").to_string()),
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
                admitted_count: r.admitted_count,
                note: r.note,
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
        logo_url: body.logo_url,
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
        logo_url: body.logo_url,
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
        degree_type: body.degree_type,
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

pub async fn update_major(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateMajorBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let cmd = UpsertMajor {
        institution_id: Uuid::nil(), // 更新时不使用
        name: body.name.trim().to_string(),
        category: body.category,
        degree_type: body.degree_type,
        keywords: body.keywords.unwrap_or_default(),
        intro: body.intro,
    };
    state
        .institution
        .update_major(&context.user, id, cmd)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "更新成功")))
}

/// 整组替换某专业的历年分数线。
pub async fn replace_major_admissions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(major_id): Path<Uuid>,
    Json(body): Json<Vec<AdmissionLineBody>>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let rows: Vec<NewAdmission> = body
        .into_iter()
        .map(|b| NewAdmission {
            year: b.year,
            exam_type: b.exam_type.trim().to_string(),
            min_score: b.min_score,
            applied_count: b.applied_count,
            admitted_count: b.admitted_count,
            note: b.note,
        })
        .collect();
    state
        .institution
        .replace_admissions(&context.user, major_id, rows)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "保存成功")))
}

pub async fn institution_admin_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<InstitutionAdminStatsDto>>, ApiError> {
    let stats: InstitutionAdminStats = state
        .institution
        .admin_stats(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        InstitutionAdminStatsDto {
            total: stats.total,
            l985: stats.l985,
            l211: stats.l211,
            double_first_class: stats.double_first_class,
            double_non: stats.double_non,
            overseas: stats.overseas,
            provinces: stats.provinces,
        },
        &request_id,
        "请求成功",
    )))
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

#[cfg(test)]
mod tests {
    use axum::extract::Query;

    use super::ListInstitutionQuery;

    fn parse(qs: &str) -> Result<ListInstitutionQuery, axum::extract::rejection::QueryRejection> {
        let uri: axum::http::Uri = format!("http://x/?{qs}").parse().expect("uri");
        Query::<ListInstitutionQuery>::try_from_uri(&uri).map(|Query(v)| v)
    }

    /// D-02 回归：分页参数负数在反序列化层拒绝（u32），不再穿透到 SQL 返 500。
    #[test]
    fn negative_pagination_fails_deserialization() {
        assert!(
            parse("page_size=-1").is_err(),
            "negative page_size must be rejected"
        );
        assert!(parse("page=-2").is_err(), "negative page must be rejected");
    }

    /// 合法分页参数正常反序列化。
    #[test]
    fn valid_pagination_deserializes() {
        let parsed = parse("page=2&page_size=20").expect("valid query");
        assert_eq!(parsed.page, Some(2));
        assert_eq!(parsed.page_size, Some(20));
    }
}

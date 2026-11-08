//! 招聘职位 HTTP handler。
//!
//! 路由（同一组 handler 同时挂 `/admin/jobs*` 与 `/teacher/jobs*`，
//! 权限与数据范围由 `JobService` 按角色判定）：
//! - `GET  /jobs`                       学生端职位广场（仅已发布）
//! - `GET  /jobs/{id}`                  职位详情（未发布仅管理员与发布人可见）
//! - `GET  /admin/jobs`、`/teacher/jobs` 管理列表（管理员全站；教师按 `mine` 收窄）
//! - `GET  .../jobs/stats`              看板统计（同上，按角色收窄）
//! - `POST .../jobs`                    新建职位（默认草稿，可指定 published）
//! - `PUT  .../jobs/{id}`               编辑职位（含标签覆盖式重绑）
//! - `DELETE .../jobs/{id}`             删除职位
//! - `POST .../jobs/{id}/publish`       上架
//! - `POST .../jobs/{id}/close`         下架
//! - `PUT  .../jobs/{id}/tags`          仅改标签
//!
//! 教师默认可见「本人所有状态 + 他人已发布」（他人行只读，`mine=true` 只看本人）；
//! 写操作始终受 `publisher_id` 约束：教师改不了别人的职位，管理员不受限制。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::job::{FacetItem, JobFilter, JobInput, JobRecord, JobStats, salary_band_range};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct JobTagDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub color: String,
}

#[derive(Serialize)]
pub struct JobDto {
    pub id: Uuid,
    pub title: String,
    pub company: String,
    pub employment_type: Option<String>,
    pub location: Option<String>,
    pub salary_min: Option<i32>,
    pub salary_max: Option<i32>,
    /// 薪资格式化文案（前端无需自己拼）。
    pub salary_text: String,
    pub degree_required: Option<String>,
    pub skills: Vec<String>,
    pub description: String,
    pub status: String,
    pub published_at: Option<DateTime<Utc>>,
    pub deadline: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub publisher_id: Uuid,
    /// 发布人账号名（管理端列表区分「我 / 他人」）。
    pub publisher_name: Option<String>,
    pub tags: Vec<JobTagDto>,
}

#[derive(Serialize)]
pub struct JobListDto {
    pub items: Vec<JobDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct JobStatsDto {
    pub total: i64,
    pub published: i64,
    pub draft: i64,
    pub closed: i64,
}

#[derive(Deserialize)]
pub struct JobListQuery {
    pub keyword: Option<String>,
    /// 标签 slug（职位分类，如 backend / algo）
    pub tag: Option<String>,
    /// 状态（仅管理端生效）
    pub status: Option<String>,
    /// 排序：newest（默认）/ salary（薪资最高）/ hot（临近截止优先）
    pub sort: Option<String>,
    /// 工作城市精确匹配（如 杭州）
    pub city: Option<String>,
    /// 职位类型精确匹配（如 全职 / 实习）
    pub employment_type: Option<String>,
    /// 月薪档：0-8 / 8-15 / 15-25 / 25-
    pub salary_band: Option<String>,
    /// 教师端：`true` 只看本人发布的职位；缺省为「本人全部 + 全站已发布」
    pub mine: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 学生端左侧筛选分面 DTO。
#[derive(serde::Serialize)]
pub struct JobFacetItemDto {
    pub name: String,
    pub key: String,
    pub count: i64,
}

#[derive(serde::Serialize)]
pub struct JobFacetsDto {
    /// 已发布职位总数
    pub total: i64,
    pub categories: Vec<JobFacetItemDto>,
    pub cities: Vec<JobFacetItemDto>,
    pub salary_bands: Vec<JobFacetItemDto>,
    pub employment_types: Vec<JobFacetItemDto>,
}

fn facet_items(items: Vec<FacetItem>) -> Vec<JobFacetItemDto> {
    items
        .into_iter()
        .map(|i| JobFacetItemDto {
            name: i.name,
            key: i.key,
            count: i.count,
        })
        .collect()
}

#[derive(Deserialize)]
pub struct JobStatsQuery {
    /// 教师端：`true` 只统计本人发布的职位
    pub mine: Option<bool>,
}

#[derive(Deserialize)]
pub struct JobBody {
    pub title: String,
    pub company: String,
    #[serde(default)]
    pub employment_type: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub salary_min: Option<i32>,
    #[serde(default)]
    pub salary_max: Option<i32>,
    #[serde(default)]
    pub degree_required: Option<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub description: String,
    /// 截止日期，`YYYY-MM-DD`
    #[serde(default)]
    pub deadline: Option<String>,
    #[serde(default)]
    pub tag_ids: Vec<Uuid>,
    /// 新建时可选：draft（默认）/ published
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Deserialize)]
pub struct JobTagsBody {
    #[serde(default)]
    pub tag_ids: Vec<Uuid>,
}

fn to_dto(job: JobRecord) -> JobDto {
    JobDto {
        salary_text: job.salary_text(),
        id: job.id,
        title: job.title,
        company: job.company,
        employment_type: job.employment_type,
        location: job.location,
        salary_min: job.salary_min,
        salary_max: job.salary_max,
        degree_required: job.degree_required,
        skills: job.skills,
        description: job.description,
        status: job.status,
        published_at: job.published_at,
        deadline: job.deadline,
        created_at: job.created_at,
        publisher_id: job.publisher_id,
        publisher_name: job.publisher_name,
        tags: job
            .tags
            .into_iter()
            .map(|t| JobTagDto {
                id: t.id,
                name: t.name,
                slug: t.slug,
                color: t.color,
            })
            .collect(),
    }
}

/// 月薪档参数解析：非法取值返回 400（而不是静默忽略，避免「筛选了却没生效」）。
fn parse_salary_band(
    band: Option<String>,
    request_id: &RequestId,
) -> Result<(Option<i32>, Option<i32>), ApiError> {
    let Some(band) = band.map(|b| b.trim().to_string()).filter(|b| !b.is_empty()) else {
        return Ok((None, None));
    };
    salary_band_range(&band)
        .map(|(low, high)| (Some(low), Some(high)))
        .ok_or_else(|| {
            AppError::validation("salary_band 取值必须是 0-8 / 8-15 / 15-25 / 25-")
                .into_api(request_id.clone())
        })
}

fn filter_from(query: JobListQuery, salary: (Option<i32>, Option<i32>)) -> JobFilter {
    JobFilter {
        keyword: query.keyword,
        tag: query.tag,
        status: query.status,
        sort: query.sort,
        city: query.city,
        employment_type: query.employment_type,
        salary_floor: salary.0,
        salary_ceil: salary.1,
        publisher_id: None,
        visible_to: None,
        page: query.page.unwrap_or(1),
        page_size: query.page_size.unwrap_or(12),
    }
}

fn body_into_input(body: JobBody, request_id: &RequestId) -> Result<JobInput, ApiError> {
    let deadline = match body
        .deadline
        .as_deref()
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
    {
        None => None,
        Some(raw) => Some(NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| {
            AppError::validation("截止日期格式必须是 YYYY-MM-DD").into_api(request_id.clone())
        })?),
    };

    Ok(JobInput {
        title: body.title,
        company: body.company,
        employment_type: body.employment_type,
        location: body.location,
        salary_min: body.salary_min,
        salary_max: body.salary_max,
        degree_required: body.degree_required,
        skills: body.skills,
        description: body.description,
        deadline,
        tag_ids: body.tag_ids,
    })
}

// ---- handler ----

/// 学生端职位广场：只返回已发布职位。
pub async fn list_jobs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<JobListQuery>,
) -> Result<Json<ApiResponse<JobListDto>>, ApiError> {
    let salary = parse_salary_band(query.salary_band.clone(), &request_id)?;
    let filter = filter_from(query, salary);
    let page = filter.page;
    let page_size = filter.page_size;
    let result = state
        .job
        .list_public(filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        JobListDto {
            items: result.items.into_iter().map(to_dto).collect(),
            total: result.total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

/// 职位详情。
/// 学生端筛选分面：类目 / 城市 / 月薪档 / 职位类型的计数（公开接口）。
pub async fn job_facets(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Result<Json<ApiResponse<JobFacetsDto>>, ApiError> {
    let facets = state
        .job
        .facets()
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        JobFacetsDto {
            total: facets.total,
            categories: facet_items(facets.categories),
            cities: facet_items(facets.cities),
            salary_bands: facet_items(facets.salary_bands),
            employment_types: facet_items(facets.employment_types),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<JobDto>>, ApiError> {
    let job = state
        .job
        .detail(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(to_dto(job), &request_id, "请求成功")))
}

/// 职位管理列表（管理员全站 / 教师仅本人）。
pub async fn list_managed_jobs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<JobListQuery>,
) -> Result<Json<ApiResponse<JobListDto>>, ApiError> {
    let mine_only = query.mine.unwrap_or(false);
    let filter = filter_from(query, (None, None));
    let page = filter.page;
    let page_size = filter.page_size;
    let result = state
        .job
        .list_managed(&context.user, filter, mine_only)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        JobListDto {
            items: result.items.into_iter().map(to_dto).collect(),
            total: result.total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

/// 管理端看板统计。
pub async fn job_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<JobStatsQuery>,
) -> Result<Json<ApiResponse<JobStatsDto>>, ApiError> {
    let JobStats {
        total,
        published,
        draft,
        closed,
    } = state
        .job
        .stats(&context.user, query.mine.unwrap_or(false))
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        JobStatsDto {
            total,
            published,
            draft,
            closed,
        },
        &request_id,
        "请求成功",
    )))
}

/// 新建职位。
pub async fn create_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<JobBody>,
) -> Result<(StatusCode, Json<ApiResponse<Uuid>>), ApiError> {
    let status = body.status.clone();
    let input = body_into_input(body, &request_id)?;
    let id = state
        .job
        .create(&context.user, input, status)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(id, &request_id, "创建成功")),
    ))
}

/// 编辑职位。
pub async fn update_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<JobBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let input = body_into_input(body, &request_id)?;
    state
        .job
        .update(&context.user, id, input)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "更新成功")))
}

/// 删除职位。
pub async fn delete_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .job
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "删除成功")))
}

/// 上架。
pub async fn publish_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .job
        .change_status(&context.user, id, "published")
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "职位已上架")))
}

/// 下架。
pub async fn close_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .job
        .change_status(&context.user, id, "closed")
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "职位已下架")))
}

/// 仅更新标签（管理端表格行内快捷操作）。
pub async fn set_job_tags(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
    Json(body): Json<JobTagsBody>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let current = state
        .job
        .detail(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let input = JobInput {
        title: current.title,
        company: current.company,
        employment_type: current.employment_type,
        location: current.location,
        salary_min: current.salary_min,
        salary_max: current.salary_max,
        degree_required: current.degree_required,
        skills: current.skills,
        description: current.description,
        deadline: current.deadline,
        tag_ids: body.tag_ids,
    };
    state
        .job
        .update(&context.user, id, input)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "标签已更新")))
}

//! 制度文件 HTTP handler：列表 / 详情 / 分类。
//!
//! 薄 Handler：仅做参数解析/校验、调用用例与 DTO 转换；身份与学校范围取自 AuthContext。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::regulation::{CategoryOption, RegulationClause, RegulationDoc, RegulationFilter};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

/// 分页上限。
const MAX_PAGE_SIZE: u32 = 100;

#[derive(Debug, Deserialize)]
pub struct RegulationListQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub keyword: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RegulationDto {
    pub id: Uuid,
    pub title: String,
    pub publisher: String,
    pub doc_no: Option<String>,
    pub version: Option<String>,
    pub effective_date: Option<NaiveDate>,
    pub status: String,
    pub category: String,
    pub content: String,
    pub clauses: Vec<RegulationClauseDto>,
}

#[derive(Debug, Serialize)]
pub struct RegulationClauseDto {
    pub id: Uuid,
    pub clause_no: Option<String>,
    pub title: Option<String>,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct CategoryOptionDto {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct RegulationListDto {
    pub list: Vec<RegulationDto>,
    pub total: i64,
}

fn validation_field(field: &'static str, reason: &str) -> AppError {
    AppError::Validation {
        message: format!("参数 {field} 不合法：{reason}"),
        details: Some(serde_json::json!({ "field": field })),
    }
}

/// 分页归一化：page 默认 1，page_size 默认 20、上限 100；空白 keyword/category 视同未传。
fn normalize_filter(query: RegulationListQuery) -> Result<RegulationFilter, AppError> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);
    if page == 0 {
        return Err(validation_field("page", "必须 ≥ 1"));
    }
    if page_size == 0 || page_size > MAX_PAGE_SIZE {
        return Err(validation_field("page_size", "必须在 1..=100"));
    }
    Ok(RegulationFilter {
        keyword: query.keyword.filter(|s| !s.trim().is_empty()),
        category: query.category.filter(|s| !s.trim().is_empty()),
        page,
        page_size,
    })
}

fn to_regulation_dto(doc: RegulationDoc) -> RegulationDto {
    RegulationDto {
        id: doc.id,
        title: doc.title,
        publisher: doc.publisher,
        doc_no: doc.doc_no,
        version: doc.version,
        effective_date: doc.effective_date,
        status: doc.status,
        category: doc.category,
        content: doc.content,
        clauses: doc.clauses.into_iter().map(to_clause_dto).collect(),
    }
}

fn to_clause_dto(c: RegulationClause) -> RegulationClauseDto {
    RegulationClauseDto {
        id: c.id,
        clause_no: c.clause_no,
        title: c.title,
        content: c.content,
    }
}

fn to_category_dto(c: CategoryOption) -> CategoryOptionDto {
    CategoryOptionDto {
        value: c.value,
        label: c.label,
    }
}

/// `GET /api/v1/regulations`
pub async fn list_regulations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<RegulationListQuery>,
) -> Result<Json<ApiResponse<RegulationListDto>>, ApiError> {
    let filter = normalize_filter(query).map_err(|e| e.into_api(request_id.clone()))?;
    match state.regulation.list(&context.user, filter).await {
        Ok((items, total)) => Ok(Json(ApiResponse::ok(
            RegulationListDto {
                list: items.into_iter().map(to_regulation_dto).collect(),
                total,
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/regulations/{id}`
pub async fn get_regulation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<RegulationDto>>, ApiError> {
    match state.regulation.get(id, &context.user).await {
        Ok(doc) => Ok(Json(ApiResponse::ok(
            to_regulation_dto(doc),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/regulations/categories`
pub async fn regulation_categories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<Vec<CategoryOptionDto>>>, ApiError> {
    match state.regulation.categories().await {
        Ok(categories) => Ok(Json(ApiResponse::ok(
            categories.into_iter().map(to_category_dto).collect(),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> RegulationListQuery {
        RegulationListQuery {
            page: None,
            page_size: None,
            keyword: None,
            category: None,
        }
    }

    #[test]
    fn normalize_filter_defaults() {
        let f = normalize_filter(query()).unwrap();
        assert_eq!(f.page, 1);
        assert_eq!(f.page_size, 20);
    }

    #[test]
    fn normalize_filter_rejects_zero_page() {
        let mut q = query();
        q.page = Some(0);
        assert!(normalize_filter(q).is_err());
    }

    #[test]
    fn normalize_filter_rejects_oversize_page_size() {
        let mut q = query();
        q.page_size = Some(MAX_PAGE_SIZE + 1);
        assert!(normalize_filter(q).is_err());
    }

    #[test]
    fn normalize_filter_trims_blank_keyword() {
        let mut q = query();
        q.keyword = Some("   ".to_string());
        let f = normalize_filter(q).unwrap();
        assert!(f.keyword.is_none());
    }
}
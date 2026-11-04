//! 知识库管理端 API：上传、列表、详情、片段、重处理、发布、归档。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；身份与范围一律来自 `AuthContext`。
//! 上传先经 `validate_document_request`（路径/查询参数），再进入 `auth_guard`。

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Extension, Multipart, Path, Query, Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::application::knowledge::{
    DocumentDetail, DocumentStatusView, DocumentSummary, UploadAccepted, UploadInput,
};
use crate::domain::knowledge::{
    ChunkRecord, DocumentFilter, DocumentRecord, DocumentStatus, JobRecord, JobStatus,
};
use crate::domain::ports::Page;
use crate::error::{ApiError, ApiResponse, AppError, ErrorCode, RequestId};
use crate::state::AppState;

/// `GET /api/v1/admin/documents` 查询参数。
#[derive(Debug, Deserialize)]
pub struct DocumentListQuery {
    pub status: Option<String>,
    pub school_id: Option<String>,
    pub campus_id: Option<String>,
    pub keyword: Option<String>,
    pub effective_date: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct JobDto {
    pub id: Uuid,
    pub status: String,
    pub stage: Option<String>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct DocumentDto {
    pub id: Uuid,
    pub title: String,
    pub document_no: Option<String>,
    pub issuing_authority: String,
    pub school_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub version_label: Option<String>,
    pub status: String,
    pub chunk_count: i64,
    pub file_type: String,
    pub file_size: i64,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
    pub archived_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct DocumentListDto {
    pub items: Vec<DocumentListItemDto>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct DocumentListItemDto {
    #[serde(flatten)]
    pub document: DocumentDto,
    pub job: Option<JobDto>,
}

#[derive(Debug, Serialize)]
pub struct DocumentDetailDto {
    pub document: DocumentDto,
    pub job: Option<JobDto>,
}

#[derive(Debug, Serialize)]
pub struct ChunkDto {
    pub id: Uuid,
    pub chunk_index: i32,
    pub heading_path: Option<String>,
    pub article_no: Option<String>,
    pub page_no: Option<i32>,
    pub excerpt: String,
    pub embedding_model: Option<String>,
    pub embedding_dimensions: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct ChunkListDto {
    pub items: Vec<ChunkDto>,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct UploadAcceptedDto {
    pub document_id: Uuid,
    pub ingestion_job_id: Uuid,
    /// 任务状态（保持契约字段名）。
    pub status: String,
    /// 文档状态，消除 `status` 语义歧义。
    pub document_status: String,
}

#[derive(Debug, Serialize)]
pub struct StatusViewDto {
    pub id: Uuid,
    pub status: String,
    pub published_at: Option<DateTime<Utc>>,
    pub archived_at: Option<DateTime<Utc>>,
}

/// `POST /api/v1/admin/documents` 上传（multipart）。
pub async fn upload_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Json<ApiResponse<UploadAcceptedDto>>, ApiError> {
    let mut multipart = multipart.map_err(|_| {
        validation_field("content_type", "必须为 multipart/form-data").into_api(request_id.clone())
    })?;

    let mut meta: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut file_name = String::new();
    let mut declared_mime: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::validation("multipart 请求体不合法").into_api(request_id.clone()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            file_name = field.file_name().unwrap_or("").to_string();
            declared_mime = field.content_type().map(str::to_string);
            let bytes = field.bytes().await.map_err(|_| {
                AppError::validation("读取上传文件失败").into_api(request_id.clone())
            })?;
            if bytes.is_empty() {
                return Err(validation_field("file", "文件为空").into_api(request_id.clone()));
            }
            file_bytes = Some(bytes.to_vec());
        } else {
            let value = field.text().await.map_err(|_| {
                AppError::validation("读取 multipart 字段失败").into_api(request_id.clone())
            })?;
            meta.insert(name, value);
        }
    }

    let bytes = file_bytes
        .ok_or_else(|| validation_field("file", "缺少上传文件").into_api(request_id.clone()))?;
    if bytes.len() as u64
        > state
            .config
            .max_document_size_mb
            .saturating_mul(1024 * 1024)
    {
        return Err(
            AppError::coded(ErrorCode::FileTooLarge, "文件超过大小上限").into_api(request_id)
        );
    }
    if file_name.is_empty() {
        return Err(validation_field("file", "缺少文件名").into_api(request_id));
    }

    let input = UploadInput {
        school_id: required_uuid(&meta, "school_id", &request_id)?,
        campus_id: optional_uuid(&meta, "campus_id", &request_id)?,
        title: required_text(&meta, "title", &request_id)?,
        issuing_authority: required_text(&meta, "issuing_authority", &request_id)?,
        document_no: optional_text(&meta, "document_no"),
        version_label: optional_text(&meta, "version_label"),
        effective_from: optional_date(&meta, "effective_from", &request_id)?,
        effective_to: optional_date(&meta, "effective_to", &request_id)?,
        original_file_name: file_name,
        declared_mime,
        bytes,
    };

    let accepted = state
        .knowledge
        .upload(input, &context.user, Some(request_id.as_str().to_string()))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::accepted(
        to_upload_dto(accepted),
        &request_id,
        "已受理，后台处理中",
    )))
}

/// `GET /api/v1/admin/documents`
pub async fn list_documents(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<DocumentListQuery>,
) -> Result<Json<ApiResponse<DocumentListDto>>, ApiError> {
    let page = normalize_page(query.page, query.page_size)
        .map_err(|err| err.into_api(request_id.clone()))?;
    let filter = DocumentFilter {
        status: query
            .status
            .as_deref()
            .map(|value| {
                DocumentStatus::from_str(value)
                    .ok_or_else(|| validation_field("status", "仅允许受控状态值"))
            })
            .transpose()
            .map_err(|err| err.into_api(request_id.clone()))?,
        school_id: query
            .school_id
            .as_deref()
            .map(|value| {
                Uuid::parse_str(value)
                    .map_err(|_| validation_field("school_id", "必须是合法的 UUID"))
            })
            .transpose()
            .map_err(|err| err.into_api(request_id.clone()))?,
        campus_id: query
            .campus_id
            .as_deref()
            .map(|value| {
                Uuid::parse_str(value)
                    .map_err(|_| validation_field("campus_id", "必须是合法的 UUID"))
            })
            .transpose()
            .map_err(|err| err.into_api(request_id.clone()))?,
        keyword: query.keyword.filter(|value| !value.trim().is_empty()),
        effective_date: query
            .effective_date
            .as_deref()
            .map(|value| {
                NaiveDate::parse_from_str(value, "%Y-%m-%d")
                    .map_err(|_| validation_field("effective_date", "必须是 YYYY-MM-DD"))
            })
            .transpose()
            .map_err(|err| err.into_api(request_id.clone()))?,
    };

    let result = state
        .knowledge
        .list(filter, &context.user, page)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let dto = DocumentListDto {
        items: result.items.into_iter().map(to_list_item_dto).collect(),
        page: page.page,
        page_size: page.page_size,
        total: result.total,
    };
    Ok(Json(ApiResponse::ok(dto, &request_id, "请求成功")))
}

/// `GET /api/v1/admin/documents/{document_id}`
pub async fn get_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<DocumentDetailDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    let detail = state
        .knowledge
        .detail(document_id, &context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_detail_dto(detail),
        &request_id,
        "请求成功",
    )))
}

/// `GET /api/v1/admin/documents/{document_id}/chunks`
pub async fn list_document_chunks(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<ChunkListDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    let chunks = state
        .knowledge
        .list_chunks(document_id, &context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let total = chunks.len() as i64;
    Ok(Json(ApiResponse::ok(
        ChunkListDto {
            items: chunks.into_iter().map(to_chunk_dto).collect(),
            total,
        },
        &request_id,
        "请求成功",
    )))
}

/// `POST /api/v1/admin/documents/{document_id}/reprocess`
pub async fn reprocess_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<UploadAcceptedDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    let accepted = state
        .knowledge
        .reprocess(
            document_id,
            &context.user,
            Some(request_id.as_str().to_string()),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::accepted(
        to_upload_dto(accepted),
        &request_id,
        "已受理，后台处理中",
    )))
}

/// `POST /api/v1/admin/documents/{document_id}/publish`
pub async fn publish_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<StatusViewDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    let view = state
        .knowledge
        .publish(
            document_id,
            &context.user,
            Some(request_id.as_str().to_string()),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_status_dto(view),
        &request_id,
        "发布成功",
    )))
}

/// `POST /api/v1/admin/documents/{document_id}/archive`
pub async fn archive_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<StatusViewDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    let view = state
        .knowledge
        .archive(
            document_id,
            &context.user,
            Some(request_id.as_str().to_string()),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        to_status_dto(view),
        &request_id,
        "归档成功",
    )))
}

/// `DELETE /api/v1/admin/documents/{document_id}` 本轮不实现：显式返回统一 404。
pub async fn delete_not_implemented(Extension(request_id): Extension<RequestId>) -> ApiError {
    AppError::not_found("接口不存在").into_api(request_id)
}

/// 前置校验：路径 UUID / `status` 枚举 / 分页边界 / 日期格式；非法参数在鉴权前 400。
pub fn validate_document_parts(path: &str, query: Option<&str>) -> Result<(), AppError> {
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    if let Some(index) = segments.iter().position(|segment| *segment == "documents")
        && let Some(candidate) = segments.get(index + 1)
    {
        Uuid::parse_str(candidate)
            .map_err(|_| validation_field("document_id", "必须是合法的 UUID"))?;
    }

    let Some(query) = query else {
        return Ok(());
    };
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "status" => {
                if DocumentStatus::from_str(value).is_none() {
                    return Err(validation_field("status", "仅允许受控状态值"));
                }
            }
            "page" => {
                let parsed: u32 = value
                    .parse()
                    .map_err(|_| validation_field("page", "必须为正整数"))?;
                if parsed == 0 {
                    return Err(validation_field("page", "必须 ≥ 1"));
                }
            }
            "page_size" => {
                let parsed: u32 = value
                    .parse()
                    .map_err(|_| validation_field("page_size", "必须为正整数"))?;
                if parsed == 0 || parsed > Page::MAX_PAGE_SIZE {
                    return Err(validation_field("page_size", "必须在 1..=100"));
                }
            }
            "school_id" | "campus_id" => {
                Uuid::parse_str(value)
                    .map_err(|_| validation_field("school_id", "必须是合法的 UUID"))?;
            }
            "effective_date" => {
                NaiveDate::parse_from_str(value, "%Y-%m-%d")
                    .map_err(|_| validation_field("effective_date", "必须是 YYYY-MM-DD"))?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// 知识库路由前置校验中间件。
pub async fn validate_document_request(request: Request, next: Next) -> Response {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_else(RequestId::generate);
    match validate_document_parts(request.uri().path(), request.uri().query()) {
        Ok(()) => next.run(request).await,
        Err(err) => err.into_api(request_id).into_response(),
    }
}

fn to_upload_dto(accepted: UploadAccepted) -> UploadAcceptedDto {
    UploadAcceptedDto {
        document_id: accepted.document_id,
        ingestion_job_id: accepted.job_id,
        status: accepted.job_status.as_str().to_string(),
        document_status: accepted.document_status.as_str().to_string(),
    }
}

fn to_list_item_dto(item: DocumentSummary) -> DocumentListItemDto {
    DocumentListItemDto {
        document: to_document_dto(&item.document, item.chunk_count),
        job: item.job.as_ref().map(to_job_dto),
    }
}

fn to_detail_dto(detail: DocumentDetail) -> DocumentDetailDto {
    DocumentDetailDto {
        document: to_document_dto(&detail.document, detail.chunk_count),
        job: detail.job.as_ref().map(to_job_dto),
    }
}

fn to_document_dto(document: &DocumentRecord, chunk_count: i64) -> DocumentDto {
    DocumentDto {
        id: document.id,
        title: document.title.clone(),
        document_no: document.document_no.clone(),
        issuing_authority: document.issuing_authority.clone(),
        school_id: document.school_id,
        campus_id: document.campus_id,
        version_label: document.version_label.clone(),
        status: document.display_status().as_str().to_string(),
        chunk_count,
        file_type: document.file_ext.clone(),
        file_size: document.size_bytes,
        effective_from: document.effective_from,
        effective_to: document.effective_to,
        created_at: document.created_at,
        published_at: document.published_at,
        archived_at: document.archived_at,
    }
}

fn to_job_dto(job: &JobRecord) -> JobDto {
    JobDto {
        id: job.id,
        status: job.status.as_str().to_string(),
        stage: job.stage.map(|stage| stage.as_str().to_string()),
        attempts: job.attempts,
        max_attempts: job.max_attempts,
        error_code: job.error_code.clone(),
        error_message: job.error_message.clone(),
        started_at: job.started_at,
        finished_at: job.finished_at,
    }
}

fn to_chunk_dto(chunk: ChunkRecord) -> ChunkDto {
    ChunkDto {
        id: chunk.id,
        chunk_index: chunk.chunk_index,
        heading_path: chunk.heading_path,
        article_no: chunk.article_no,
        page_no: chunk.page_no,
        excerpt: excerpt(&chunk.content, 120),
        embedding_model: chunk.embedding_model,
        embedding_dimensions: chunk.embedding_dimensions,
    }
}

fn to_status_dto(view: DocumentStatusView) -> StatusViewDto {
    StatusViewDto {
        id: view.id,
        status: view.status.as_str().to_string(),
        published_at: view.published_at,
        archived_at: view.archived_at,
    }
}

fn excerpt(content: &str, max_chars: usize) -> String {
    let mut text: String = content.chars().take(max_chars).collect();
    if content.chars().count() > max_chars {
        text.push('…');
    }
    text
}

fn normalize_page(page: Option<u32>, page_size: Option<u32>) -> Result<Page, AppError> {
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(20);
    if page == 0 {
        return Err(validation_field("page", "必须 ≥ 1"));
    }
    if page_size == 0 || page_size > Page::MAX_PAGE_SIZE {
        return Err(validation_field("page_size", "必须在 1..=100"));
    }
    Ok(Page { page, page_size })
}

fn parse_document_id(raw: &str, request_id: &RequestId) -> Result<Uuid, ApiError> {
    Uuid::parse_str(raw).map_err(|_| {
        validation_field("document_id", "必须是合法的 UUID").into_api(request_id.clone())
    })
}

fn validation_field(field: &'static str, reason: &'static str) -> AppError {
    AppError::Validation {
        message: format!("{field}：{reason}"),
        details: Some(serde_json::json!({ "field": field })),
    }
}

fn required_text(
    meta: &std::collections::HashMap<String, String>,
    key: &'static str,
    request_id: &RequestId,
) -> Result<String, ApiError> {
    match meta
        .get(key)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
    {
        Some(value) => Ok(value.to_string()),
        None => Err(validation_field(key, "不能为空").into_api(request_id.clone())),
    }
}

fn optional_text(meta: &std::collections::HashMap<String, String>, key: &str) -> Option<String> {
    meta.get(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn required_uuid(
    meta: &std::collections::HashMap<String, String>,
    key: &'static str,
    request_id: &RequestId,
) -> Result<Uuid, ApiError> {
    let raw = required_text(meta, key, request_id)?;
    Uuid::parse_str(&raw)
        .map_err(|_| validation_field(key, "必须是合法的 UUID").into_api(request_id.clone()))
}

fn optional_uuid(
    meta: &std::collections::HashMap<String, String>,
    key: &'static str,
    request_id: &RequestId,
) -> Result<Option<Uuid>, ApiError> {
    match optional_text(meta, key) {
        None => Ok(None),
        Some(raw) => Uuid::parse_str(&raw)
            .map(Some)
            .map_err(|_| validation_field(key, "必须是合法的 UUID").into_api(request_id.clone())),
    }
}

fn optional_date(
    meta: &std::collections::HashMap<String, String>,
    key: &'static str,
    request_id: &RequestId,
) -> Result<Option<NaiveDate>, ApiError> {
    match optional_text(meta, key) {
        None => Ok(None),
        Some(raw) => NaiveDate::parse_from_str(&raw, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| validation_field(key, "必须是 YYYY-MM-DD").into_api(request_id.clone())),
    }
}

#[allow(dead_code)]
fn _status_helper(status: JobStatus) -> &'static str {
    status.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_and_query_validation_rejects_bad_values() {
        assert!(validate_document_parts("/admin/documents", None).is_ok());
        assert!(validate_document_parts("/admin/documents/not-a-uuid", None).is_err());
        assert!(validate_document_parts("/admin/documents", Some("page_size=101")).is_err());
        assert!(validate_document_parts("/admin/documents", Some("status=unknown")).is_err());
        assert!(
            validate_document_parts("/admin/documents", Some("effective_date=2026-13-01")).is_err()
        );
    }

    #[test]
    fn excerpt_truncates_by_chars() {
        assert_eq!(excerpt("abcdef", 3), "abc…");
        assert_eq!(excerpt("abc", 3), "abc");
    }
}

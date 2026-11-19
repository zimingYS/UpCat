//! 知识库管理端 API：上传、列表、详情、片段、重处理、发布、归档。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；身份与范围一律来自 `AuthContext`。
//! 上传先经 `validate_document_request`（路径/查询参数），再进入 `auth_guard`。

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Extension, Multipart, Path, Query, Request, State};
use axum::http::StatusCode;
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
    /// 语料分类 slug（general/resume/employ/postgrad/interview/abroad…）
    pub category: Option<String>,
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
    pub category: String,
    /// 语料来源：upload（上传）/ article（文章同步）
    pub source_type: String,
    pub document_no: Option<String>,
    pub issuing_authority: String,
    pub version_label: Option<String>,
    pub status: String,
    pub chunk_count: i64,
    pub char_count: i64,
    /// 已向量化片段数（0 且 chunk_count>0 表示待向量化）
    pub embedded_count: i64,
    pub original_file_name: String,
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

/// 更新文档描述字段的请求体（标题/发文单位/分类必填，其余可空）。
#[derive(Debug, Deserialize)]
pub struct DocumentUpdateBody {
    pub title: String,
    pub category: String,
    pub issuing_authority: String,
    pub document_no: Option<String>,
    pub version_label: Option<String>,
    pub effective_from: Option<String>,
    pub effective_to: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CategoryCountDto {
    pub category: String,
    pub total: i64,
    pub published: i64,
}

#[derive(Debug, Serialize)]
pub struct DocumentStatsDto {
    pub total: i64,
    pub published: i64,
    pub pending_review: i64,
    pub processing: i64,
    pub failed: i64,
    pub archived: i64,
    pub chunk_total: i64,
    pub embedded_chunk_total: i64,
    /// 是否存在向量（true 时检索走向量，否则关键词兜底）
    pub vector_ready: bool,
    /// 是否配置了 Embedding 服务（未配置时"重新入库"只切分不向量化）
    pub embedding_configured: bool,
    pub embedding_model: String,
    pub by_category: Vec<CategoryCountDto>,
}

/// 检索测试请求体。
#[derive(Debug, Deserialize)]
pub struct RetrievalTestBody {
    pub query: String,
    #[serde(default)]
    pub limit: Option<usize>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub include_unpublished: bool,
}

#[derive(Debug, Serialize)]
pub struct RetrievalHitDto {
    pub chunk_id: Uuid,
    pub document_id: Uuid,
    pub document_title: String,
    pub category: String,
    pub source_type: String,
    pub heading_path: Option<String>,
    pub excerpt: String,
    pub score: f32,
}

#[derive(Debug, Serialize)]
pub struct RetrievalTestDto {
    /// vector / keyword
    pub mode: String,
    pub took_ms: u64,
    pub vector_ready: bool,
    pub hits: Vec<RetrievalHitDto>,
}

/// 向量回填结果。
#[derive(Debug, Serialize)]
pub struct BackfillDto {
    /// 本轮扫描到的待补片段数
    pub scanned: i64,
    pub embedded: i64,
    pub failed: i64,
    /// 仍缺向量的片段数；`> 0` 说明可以再执行一次
    pub remaining: i64,
    pub model: String,
    pub dimensions: usize,
}

/// `POST /api/v1/admin/documents/embeddings/backfill`
/// 给存量片段补向量：只写 `embedding` 三列，不重切分、不改文档状态。
pub async fn backfill_embeddings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<BackfillDto>>, ApiError> {
    let outcome = state
        .knowledge
        .backfill_embeddings(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        BackfillDto {
            scanned: outcome.scanned,
            embedded: outcome.embedded,
            failed: outcome.failed,
            remaining: outcome.remaining,
            model: outcome.model,
            dimensions: outcome.dimensions,
        },
        &request_id,
        "回填完成",
    )))
}

/// `POST /api/v1/admin/documents/{document_id}/embeddings`
/// 单文档「重新向量化」：只给该文档缺失向量的片段补 embedding。
pub async fn embed_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<BackfillDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    let outcome = state
        .knowledge
        .embed_document(document_id, &context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        BackfillDto {
            scanned: outcome.scanned,
            embedded: outcome.embedded,
            failed: outcome.failed,
            remaining: outcome.remaining,
            model: outcome.model,
            dimensions: outcome.dimensions,
        },
        &request_id,
        "向量化完成",
    )))
}

/// `POST /api/v1/admin/documents` 上传（multipart）。
pub async fn upload_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<ApiResponse<UploadAcceptedDto>>), ApiError> {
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
        title: required_text(&meta, "title", &request_id)?,
        category: meta.get("category").cloned().unwrap_or_default(),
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

    // 异步受理语义：HTTP 202 与包络 code 一致（D-08），按状态码判断的客户端不误判
    Ok((
        StatusCode::ACCEPTED,
        Json(ApiResponse::accepted(
            to_upload_dto(accepted),
            &request_id,
            "已受理，后台处理中",
        )),
    ))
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
        category: query.category.filter(|value| !value.trim().is_empty()),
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
) -> Result<(StatusCode, Json<ApiResponse<UploadAcceptedDto>>), ApiError> {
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
    // 异步受理语义：HTTP 202 与包络 code 一致（D-08）
    Ok((
        StatusCode::ACCEPTED,
        Json(ApiResponse::accepted(
            to_upload_dto(accepted),
            &request_id,
            "已受理，后台处理中",
        )),
    ))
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

/// `PUT /api/v1/admin/documents/{document_id}` 更新描述字段（文件与片段不变）。
pub async fn update_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
    Json(body): Json<DocumentUpdateBody>,
) -> Result<Json<ApiResponse<DocumentDetailDto>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    state
        .knowledge
        .update_metadata(
            document_id,
            body.title,
            body.category,
            body.issuing_authority,
            body.document_no,
            body.version_label,
            parse_optional_date(body.effective_from.as_deref(), &request_id)?,
            parse_optional_date(body.effective_to.as_deref(), &request_id)?,
            &context.user,
            Some(request_id.as_str().to_string()),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let detail = state
        .knowledge
        .detail(document_id, &context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        to_detail_dto(detail),
        &request_id,
        "保存成功",
    )))
}

/// `DELETE /api/v1/admin/documents/{document_id}`
pub async fn delete_document(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(document_id): Path<String>,
) -> Result<Json<ApiResponse<serde_json::Value>>, ApiError> {
    let document_id = parse_document_id(&document_id, &request_id)?;
    state
        .knowledge
        .delete(
            document_id,
            &context.user,
            Some(request_id.as_str().to_string()),
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        serde_json::json!({ "deleted": true }),
        &request_id,
        "已删除",
    )))
}

/// `GET /api/v1/admin/documents/stats` 看板统计。
pub async fn document_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<DocumentStatsDto>>, ApiError> {
    let stats = state
        .knowledge
        .stats(&context.user)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let embedding_configured = !state.config.ai_embedding_model.trim().is_empty()
        && !state.config.ai_api_key.trim().is_empty();

    Ok(Json(ApiResponse::ok(
        DocumentStatsDto {
            total: stats.total,
            published: stats.published,
            pending_review: stats.pending_review,
            processing: stats.processing,
            failed: stats.failed,
            archived: stats.archived,
            chunk_total: stats.chunk_total,
            embedded_chunk_total: stats.embedded_chunk_total,
            vector_ready: stats.embedded_chunk_total > 0,
            embedding_configured,
            embedding_model: if embedding_configured {
                state.config.ai_embedding_model.clone()
            } else {
                String::new()
            },
            by_category: stats
                .by_category
                .into_iter()
                .map(|item| CategoryCountDto {
                    category: item.category,
                    total: item.total,
                    published: item.published,
                })
                .collect(),
        },
        &request_id,
        "请求成功",
    )))
}

/// `POST /api/v1/admin/documents/search` 检索测试（RAG 召回验证）。
pub async fn search_documents(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(body): Json<RetrievalTestBody>,
) -> Result<Json<ApiResponse<RetrievalTestDto>>, ApiError> {
    let limit = body.limit.unwrap_or(8);
    let outcome = state
        .knowledge
        .search(
            crate::domain::knowledge::RetrievalQuery {
                text: body.query,
                limit,
                categories: body.categories,
                include_unpublished: body.include_unpublished,
            },
            &context.user,
        )
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        RetrievalTestDto {
            mode: outcome.mode.as_str().to_string(),
            took_ms: outcome.took_ms,
            vector_ready: outcome.vector_ready,
            hits: outcome
                .hits
                .into_iter()
                .map(|hit| RetrievalHitDto {
                    chunk_id: hit.chunk_id,
                    document_id: hit.document_id,
                    document_title: hit.document_title,
                    category: hit.category,
                    source_type: hit.source_type,
                    heading_path: hit.heading_path,
                    excerpt: hit.excerpt,
                    score: hit.score,
                })
                .collect(),
        },
        &request_id,
        "请求成功",
    )))
}

/// 前置校验：路径 UUID / `status` 枚举 / 分页边界 / 日期格式；非法参数在鉴权前 400。
pub fn validate_document_parts(path: &str, query: Option<&str>) -> Result<(), AppError> {
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    if let Some(index) = segments.iter().position(|segment| *segment == "documents")
        && let Some(candidate) = segments.get(index + 1)
        // `stats` / `search` / `embeddings` 是保留字路由，不按 UUID 校验。
        && !matches!(*candidate, "stats" | "search" | "embeddings")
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
            "category" => {
                if value.chars().count() > 32 {
                    return Err(validation_field("category", "不得超过 32 字符"));
                }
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
        document: to_document_dto(
            &item.document,
            item.chunk_count,
            item.char_count,
            item.embedded_count,
        ),
        job: item.job.as_ref().map(to_job_dto),
    }
}

fn to_detail_dto(detail: DocumentDetail) -> DocumentDetailDto {
    DocumentDetailDto {
        document: to_document_dto(
            &detail.document,
            detail.chunk_count,
            detail.char_count,
            detail.embedded_count,
        ),
        job: detail.job.as_ref().map(to_job_dto),
    }
}

fn to_document_dto(
    document: &DocumentRecord,
    chunk_count: i64,
    char_count: i64,
    embedded_count: i64,
) -> DocumentDto {
    DocumentDto {
        id: document.id,
        title: document.title.clone(),
        category: document.category.clone(),
        source_type: document.source_type.clone(),
        document_no: document.document_no.clone(),
        issuing_authority: document.issuing_authority.clone(),
        version_label: document.version_label.clone(),
        status: document.display_status().as_str().to_string(),
        chunk_count,
        char_count,
        embedded_count,
        original_file_name: document.original_file_name.clone(),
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
        // 片段列表用于人工校验切分质量，给足上下文（240 字 + 省略号）。
        excerpt: excerpt(&chunk.content, 240),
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

fn parse_optional_date(
    value: Option<&str>,
    request_id: &RequestId,
) -> Result<Option<NaiveDate>, ApiError> {
    match value.map(str::trim).filter(|raw| !raw.is_empty()) {
        None => Ok(None),
        Some(raw) => NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| {
                validation_field("effective_date", "必须是 YYYY-MM-DD").into_api(request_id.clone())
            }),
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

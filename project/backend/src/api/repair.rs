//! 报修 API：11 个薄 Handler（分类查询 / 创建 / 本人列表 / 详情 / 事件 / 确认完成 /
//! 管理端列表、详情、受理、开始处理、请求确认）。
//!
//! 薄 Handler 约定：只做参数解析/校验、调用用例与 DTO 转换；状态机与字段规则在 `domain`/`application`。
//! 身份与学校范围一律取自 `AuthContext`，**不读取**请求体/查询参数中的 `user_id`/`creator_id`/角色。

use axum::Json;
use axum::extract::{Extension, FromRequest, Path, Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::application::repair::CreateRepairInput;
use crate::domain::repair::{
    Page, RepairCategory, RepairStatus, RepairTicket, RepairTicketEvent, TicketFilter,
    TransitionAction,
};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

/// 自定义 JSON 提取器：把 axum 的 `JsonRejection` 映射为统一 400 包络，
/// 避免默认拒绝体破坏 `api.md` §1.3 的响应结构。
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: serde::de::DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let request_id = req
            .extensions()
            .get::<RequestId>()
            .cloned()
            .unwrap_or_else(RequestId::generate);
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(ApiJson(value)),
            Err(rejection) => Err(AppError::Validation {
                message: format!("请求体不合法：{}", rejection.body_text()),
                details: None,
            }
            .into_api(request_id)),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RepairCreateRequest {
    pub category_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub building: String,
    pub room: String,
    pub location_detail: Option<String>,
    pub description: String,
    /// 附件本轮不落库（R6）；字段保留以便前端契约稳定。
    #[serde(default)]
    pub attachment_ids: Option<Vec<Uuid>>,
    /// 创建幂等键（R3 默认引入）。
    #[serde(default)]
    pub client_request_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RepairListQuery {
    pub status: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct AdminRepairListQuery {
    pub status: Option<String>,
    pub school_id: Option<String>,
    pub campus_id: Option<String>,
    pub category_id: Option<String>,
    pub created_from: Option<String>,
    pub created_to: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// P1 请求体：`cancel` 原因可选（P1-R6/R8 建议默认，待裁定）。
#[derive(Debug, Deserialize)]
pub struct CancelRequest {
    #[serde(default)]
    pub reason: Option<String>,
}

/// P1 请求体：`reject` 原因**必填**（用 `Option` 接收以便 400 携带 `details.field`）。
#[derive(Debug, Deserialize)]
pub struct RejectRequest {
    #[serde(default)]
    pub reason: Option<String>,
}

/// P1 请求体：`reopen` 原因**必填**。
#[derive(Debug, Deserialize)]
pub struct ReopenRequest {
    #[serde(default)]
    pub reason: Option<String>,
}

/// P1 请求体：`assign` 的目标处理人（命名避开 `application::repair::AssignRequest`）。
#[derive(Debug, Deserialize)]
pub struct AssignRepairBody {
    #[serde(default)]
    pub assignee_id: Option<Uuid>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CategoryDto {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Serialize)]
pub struct CategoryListDto {
    pub items: Vec<CategoryDto>,
}

#[derive(Debug, Serialize)]
pub struct CreatedDto {
    pub id: Uuid,
    pub ticket_no: String,
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct TicketItemDto {
    pub id: Uuid,
    pub ticket_no: String,
    pub status: &'static str,
    pub category_id: Uuid,
    pub building: String,
    pub room: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TicketDetailDto {
    pub id: Uuid,
    pub ticket_no: String,
    pub status: &'static str,
    pub category_id: Uuid,
    pub school_id: Uuid,
    pub campus_id: Option<Uuid>,
    pub creator_id: Uuid,
    pub building: String,
    pub room: String,
    pub location_detail: Option<String>,
    pub description: String,
    pub assignee_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct EventDto {
    pub id: Uuid,
    pub operator_id: Uuid,
    pub old_status: Option<&'static str>,
    pub new_status: &'static str,
    pub remark: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct EventsDto {
    pub items: Vec<EventDto>,
}

#[derive(Debug, Serialize)]
pub struct PageDto<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct TicketStatusDto {
    pub id: Uuid,
    pub ticket_no: String,
    pub status: &'static str,
}

fn validation_field(field: &'static str, reason: &str) -> AppError {
    AppError::Validation {
        message: format!("参数 {field} 不合法：{reason}"),
        details: Some(serde_json::json!({ "field": field })),
    }
}

/// 解析并校验 `status`（仅受控七值）。
fn parse_status_param(
    raw: Option<&str>,
    request_id: &RequestId,
) -> Result<Option<RepairStatus>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => RepairStatus::from_str(value).map(Some).ok_or_else(|| {
            validation_field("status", "仅允许受控状态值").into_api(request_id.clone())
        }),
    }
}

fn parse_uuid_param(
    raw: Option<&str>,
    field: &'static str,
    request_id: &RequestId,
) -> Result<Option<Uuid>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => Uuid::parse_str(value.trim())
            .map(Some)
            .map_err(|_| validation_field(field, "必须是合法的 UUID").into_api(request_id.clone())),
    }
}

fn parse_date_param(
    raw: Option<&str>,
    field: &'static str,
    request_id: &RequestId,
) -> Result<Option<NaiveDate>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
            .map(Some)
            .map_err(|_| validation_field(field, "必须是 YYYY-MM-DD").into_api(request_id.clone())),
    }
}

/// 分页归一化：`page` 默认 1，`page_size` 默认 20、上限 100。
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

/// 查询串/路径段前置校验（供中间件复用，使非法参数在**鉴权前** 400）。
pub fn validate_repair_parts(path: &str, query: Option<&str>) -> Result<(), AppError> {
    // 路径：`/repairs/{ticket_id}`、`/admin/repairs/{ticket_id}/...` 中的 id 段必须是 UUID。
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    if let Some(index) = segments.iter().position(|segment| *segment == "repairs") {
        if let Some(candidate) = segments.get(index + 1) {
            Uuid::parse_str(candidate)
                .map_err(|_| validation_field("ticket_id", "必须是合法的 UUID"))?;
        }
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
                if RepairStatus::from_str(value).is_none() {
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
            "school_id" => {
                Uuid::parse_str(value)
                    .map_err(|_| validation_field("school_id", "必须是合法的 UUID"))?;
            }
            "campus_id" => {
                Uuid::parse_str(value)
                    .map_err(|_| validation_field("campus_id", "必须是合法的 UUID"))?;
            }
            "category_id" => {
                Uuid::parse_str(value)
                    .map_err(|_| validation_field("category_id", "必须是合法的 UUID"))?;
            }
            "created_from" => {
                NaiveDate::parse_from_str(value, "%Y-%m-%d")
                    .map_err(|_| validation_field("created_from", "必须是 YYYY-MM-DD"))?;
            }
            "created_to" => {
                NaiveDate::parse_from_str(value, "%Y-%m-%d")
                    .map_err(|_| validation_field("created_to", "必须是 YYYY-MM-DD"))?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// 报修路由前置校验中间件：非法参数在**鉴权前**返回 400（fail fast）。
pub async fn validate_repair_request(request: Request, next: Next) -> Response {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_else(RequestId::generate);
    match validate_repair_parts(request.uri().path(), request.uri().query()) {
        Ok(()) => next.run(request).await,
        Err(err) => err.into_api(request_id).into_response(),
    }
}

/// `GET /api/v1/repair-categories`
pub async fn list_repair_categories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<CategoryListDto>>, ApiError> {
    match state.repair.list_categories(&context.user).await {
        Ok(categories) => Ok(Json(ApiResponse::ok(
            CategoryListDto {
                items: categories.into_iter().map(to_category_dto).collect(),
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/repairs`（学生；201）
pub async fn create_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    ApiJson(payload): ApiJson<RepairCreateRequest>,
) -> Result<(StatusCode, Json<ApiResponse<CreatedDto>>), ApiError> {
    let input = CreateRepairInput {
        category_id: payload.category_id,
        campus_id: payload.campus_id,
        building: payload.building,
        room: payload.room,
        location_detail: payload.location_detail,
        description: payload.description,
        client_request_id: payload.client_request_id,
    };
    match state.repair.create(input, &context.user).await {
        Ok(created) => Ok((
            StatusCode::CREATED,
            Json(ApiResponse::created(
                CreatedDto {
                    id: created.id,
                    ticket_no: created.ticket_no,
                    status: RepairStatus::Submitted.as_str(),
                },
                &request_id,
                "创建成功",
            )),
        )),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/repairs`（学生本人）
pub async fn list_my_repairs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<RepairListQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<PageDto<TicketItemDto>>>, ApiError> {
    let status = parse_status_param(query.status.as_deref(), &request_id)?;
    let page = normalize_page(query.page, query.page_size)
        .map_err(|err| err.into_api(request_id.clone()))?;
    match state.repair.list_mine(&context.user, status, page).await {
        Ok(result) => Ok(Json(ApiResponse::ok(
            to_page_dto(result, page, to_ticket_item_dto),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/repairs/{ticket_id}`
pub async fn get_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TicketDetailDto>>, ApiError> {
    match state.repair.get(ticket_id, &context.user).await {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_ticket_detail_dto(ticket),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/repairs/{ticket_id}/events`
pub async fn list_repair_events(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<EventsDto>>, ApiError> {
    match state.repair.list_events(ticket_id, &context.user).await {
        Ok(events) => Ok(Json(ApiResponse::ok(
            EventsDto {
                items: events.into_iter().map(to_event_dto).collect(),
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/repairs/{ticket_id}/confirm-completion`（本人）
pub async fn confirm_completion(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    run_transition(
        &state,
        ticket_id,
        TransitionAction::ConfirmCompletion,
        &context,
        request_id,
    )
    .await
}

/// `GET /api/v1/admin/repairs`（服务管理员）
pub async fn admin_list_repairs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<AdminRepairListQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<PageDto<TicketItemDto>>>, ApiError> {
    let status = parse_status_param(query.status.as_deref(), &request_id)?;
    let school_id = parse_uuid_param(query.school_id.as_deref(), "school_id", &request_id)?;
    let campus_id = parse_uuid_param(query.campus_id.as_deref(), "campus_id", &request_id)?;
    let category_id = parse_uuid_param(query.category_id.as_deref(), "category_id", &request_id)?;
    let created_from =
        parse_date_param(query.created_from.as_deref(), "created_from", &request_id)?;
    let created_to = parse_date_param(query.created_to.as_deref(), "created_to", &request_id)?;
    let page = normalize_page(query.page, query.page_size)
        .map_err(|err| err.into_api(request_id.clone()))?;

    let filter = TicketFilter {
        status,
        category_id,
        created_from,
        created_to,
    };
    match state
        .repair
        .list_scope(&context.user, &filter, school_id, campus_id, page)
        .await
    {
        Ok(result) => Ok(Json(ApiResponse::ok(
            to_page_dto(result, page, to_ticket_item_dto),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/admin/repairs/{ticket_id}`（服务管理员）
pub async fn admin_get_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TicketDetailDto>>, ApiError> {
    match state.repair.get(ticket_id, &context.user).await {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_ticket_detail_dto(ticket),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/admin/repairs/{ticket_id}/accept`
pub async fn accept_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    run_transition(
        &state,
        ticket_id,
        TransitionAction::Accept,
        &context,
        request_id,
    )
    .await
}

/// `POST /api/v1/admin/repairs/{ticket_id}/start`
pub async fn start_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    run_transition(
        &state,
        ticket_id,
        TransitionAction::Start,
        &context,
        request_id,
    )
    .await
}

/// `POST /api/v1/admin/repairs/{ticket_id}/request-confirmation`
pub async fn request_confirmation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    run_transition(
        &state,
        ticket_id,
        TransitionAction::RequestConfirmation,
        &context,
        request_id,
    )
    .await
}

/// `POST /api/v1/repairs/{ticket_id}/cancel`（工单本人；原因可选）
pub async fn cancel_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
    ApiJson(payload): ApiJson<CancelRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    match state
        .repair
        .transition_with_reason(
            ticket_id,
            TransitionAction::Cancel,
            payload.reason,
            &context.user,
        )
        .await
    {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_status_dto(ticket),
            &request_id,
            "操作成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/admin/repairs/{ticket_id}/reject`（服务管理员；原因必填）
pub async fn reject_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
    ApiJson(payload): ApiJson<RejectRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    match state
        .repair
        .transition_with_reason(
            ticket_id,
            TransitionAction::Reject,
            payload.reason,
            &context.user,
        )
        .await
    {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_status_dto(ticket),
            &request_id,
            "操作成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/admin/repairs/{ticket_id}/assign`（服务管理员；`assignee_id` 必填）
pub async fn assign_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
    ApiJson(payload): ApiJson<AssignRepairBody>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    match state
        .repair
        .assign(
            ticket_id,
            payload.assignee_id,
            payload.reason,
            &context.user,
        )
        .await
    {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_status_dto(ticket),
            &request_id,
            "操作成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `POST /api/v1/admin/repairs/{ticket_id}/reopen`（服务管理员；原因必填）
pub async fn reopen_repair(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(ticket_id): Path<Uuid>,
    context: AuthContext,
    ApiJson(payload): ApiJson<ReopenRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    match state
        .repair
        .transition_with_reason(
            ticket_id,
            TransitionAction::Reopen,
            payload.reason,
            &context.user,
        )
        .await
    {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_status_dto(ticket),
            &request_id,
            "操作成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `PATCH /api/v1/repairs/{ticket_id}` / `PATCH /api/v1/admin/repairs/{ticket_id}`：
/// 本轮**不提供**允许客户端任意设置 `status` 的通用接口（api.md §5.3 禁止项），显式返回 404。
pub async fn patch_not_implemented(Extension(request_id): Extension<RequestId>) -> ApiError {
    AppError::not_found("接口不存在").into_api(request_id)
}

/// 四个迁移 Handler 的共用逻辑（保持各 Handler 均为薄封装）。
async fn run_transition(
    state: &AppState,
    ticket_id: Uuid,
    action: TransitionAction,
    context: &AuthContext,
    request_id: RequestId,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError> {
    match state
        .repair
        .transition(ticket_id, action, &context.user)
        .await
    {
        Ok(ticket) => Ok(Json(ApiResponse::ok(
            to_status_dto(ticket),
            &request_id,
            "操作成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_category_dto(category: RepairCategory) -> CategoryDto {
    CategoryDto {
        id: category.id,
        name: category.name,
        code: category.code,
        sort_order: category.sort_order,
    }
}

fn to_ticket_item_dto(ticket: RepairTicket) -> TicketItemDto {
    TicketItemDto {
        id: ticket.id,
        ticket_no: ticket.ticket_no,
        status: ticket.status.as_str(),
        category_id: ticket.category_id,
        building: ticket.building,
        room: ticket.room,
        created_at: ticket.created_at,
    }
}

fn to_ticket_detail_dto(ticket: RepairTicket) -> TicketDetailDto {
    TicketDetailDto {
        id: ticket.id,
        ticket_no: ticket.ticket_no,
        status: ticket.status.as_str(),
        category_id: ticket.category_id,
        school_id: ticket.school_id,
        campus_id: ticket.campus_id,
        creator_id: ticket.creator_id,
        building: ticket.building,
        room: ticket.room,
        location_detail: ticket.location_detail,
        description: ticket.description,
        assignee_id: ticket.assignee_id,
        created_at: ticket.created_at,
        updated_at: ticket.updated_at,
    }
}

fn to_event_dto(event: RepairTicketEvent) -> EventDto {
    EventDto {
        id: event.id,
        operator_id: event.operator_id,
        old_status: event.old_status.map(RepairStatus::as_str),
        new_status: event.new_status.as_str(),
        remark: event.remark,
        created_at: event.created_at,
    }
}

fn to_status_dto(ticket: RepairTicket) -> TicketStatusDto {
    TicketStatusDto {
        id: ticket.id,
        ticket_no: ticket.ticket_no,
        status: ticket.status.as_str(),
    }
}

fn to_page_dto<T, U>(
    result: crate::domain::repair::PageResult<T>,
    page: Page,
    convert: fn(T) -> U,
) -> PageDto<U> {
    PageDto {
        items: result.items.into_iter().map(convert).collect(),
        page: page.page,
        page_size: page.page_size,
        total: result.total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_query_and_path_params_map_to_400() {
        let cases: [(&str, Option<&str>); 7] = [
            ("/api/v1/repairs", Some("status=closed")),
            ("/api/v1/repairs", Some("page=0")),
            ("/api/v1/repairs", Some("page_size=101")),
            ("/api/v1/repairs", Some("page=abc")),
            ("/api/v1/admin/repairs", Some("school_id=not-a-uuid")),
            ("/api/v1/admin/repairs", Some("created_from=2026-13-99")),
            ("/api/v1/repairs/not-a-uuid", None),
        ];
        for (path, query) in cases {
            let err = validate_repair_parts(path, query).unwrap_err();
            assert_eq!(
                err.status_code(),
                StatusCode::BAD_REQUEST,
                "path={path} query={query:?}"
            );
        }
    }

    #[test]
    fn valid_query_and_path_pass() {
        assert!(validate_repair_parts("/api/v1/repairs", None).is_ok());
        assert!(
            validate_repair_parts(
                "/api/v1/repairs",
                Some("status=submitted&page=1&page_size=20")
            )
            .is_ok()
        );
        let uuid = Uuid::new_v4().to_string();
        assert!(validate_repair_parts(&format!("/api/v1/repairs/{uuid}"), None).is_ok());
        assert!(
            validate_repair_parts(&format!("/api/v1/admin/repairs/{uuid}/accept"), None).is_ok()
        );
    }

    #[test]
    fn page_normalization_bounds() {
        assert_eq!(
            normalize_page(None, None).unwrap(),
            Page {
                page: 1,
                page_size: 20
            }
        );
        assert!(normalize_page(Some(0), None).is_err());
        assert!(normalize_page(None, Some(0)).is_err());
        assert!(normalize_page(None, Some(101)).is_err());
        assert!(normalize_page(Some(2), Some(50)).is_ok());
    }
}

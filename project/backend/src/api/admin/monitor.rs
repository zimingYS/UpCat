//! 智能体运行记录 HTTP handler（管理端）。
//!
//! 路由：
//! - `GET /admin/agent-runs`        列表（状态 / 分页）
//! - `GET /admin/agent-runs/stats`  概览（成功率、平均耗时、token、意图分布）
//! - `GET /admin/agent-runs/{id}`   详情（含节点事件时间线）
//! - `DELETE /admin/agent-runs`     清空（可按状态过滤）
//! - `DELETE /admin/agent-runs/{id}` 删除单条
//!
//! AI 引擎未接入时 `total` 为 0，属于真实状态；前端据此展示引导式空态。

use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::domain::agent_run::{AgentRunFilter, AgentRunRecord};
use crate::error::{ApiError, ApiResponse, RequestId};
use crate::state::AppState;

// ---- DTO ----

#[derive(Serialize)]
pub struct AgentRunDto {
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub thread_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub user_name: Option<String>,
    pub intent: Option<String>,
    pub graph_version: Option<String>,
    pub total_tokens: i32,
    pub total_cost_ms: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct NodeEventDto {
    pub node: String,
    /// 引擎写入的中文节点名；缺失时前端回退到 `node`。
    pub label: Option<String>,
    pub status: String,
    pub cost_ms: i64,
    pub detail: Option<String>,
}

#[derive(Serialize)]
pub struct AgentRunDetailDto {
    #[serde(flatten)]
    pub run: AgentRunDto,
    /// 节点事件时间线（由 `node_stats` 解析）
    pub events: Vec<NodeEventDto>,
    /// 原始 `node_stats`，便于排查不常见的结构
    pub node_stats: Value,
}

#[derive(Serialize)]
pub struct AgentRunListDto {
    pub items: Vec<AgentRunDto>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Serialize)]
pub struct IntentCountDto {
    pub name: String,
    pub count: i64,
}

#[derive(Serialize)]
pub struct AgentRunStatsDto {
    pub total: i64,
    pub success: i64,
    pub failed: i64,
    pub running: i64,
    pub avg_cost_ms: i64,
    pub total_tokens: i64,
    pub intents: Vec<IntentCountDto>,
    /// AI 引擎是否已配置（未配置时前端提示「接入后自动产生数据」）
    pub engine_configured: bool,
}

#[derive(Serialize)]
pub struct ClearRunsDto {
    pub deleted: u64,
}

#[derive(Deserialize)]
pub struct AgentRunListQuery {
    pub status: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 清空运行记录的查询参数：`?status=failed` 只清失败的。
#[derive(Deserialize)]
pub struct ClearRunsQuery {
    pub status: Option<String>,
}

fn to_dto(record: AgentRunRecord) -> AgentRunDto {
    AgentRunDto {
        id: record.id,
        session_id: record.session_id,
        thread_id: record.thread_id,
        user_id: record.user_id,
        user_name: record.user_name,
        intent: record.intent,
        graph_version: record.graph_version,
        total_tokens: record.total_tokens,
        total_cost_ms: record.total_cost_ms,
        status: record.status,
        created_at: record.created_at,
    }
}

// ---- handler ----

pub async fn list_agent_runs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<AgentRunListQuery>,
) -> Result<Json<ApiResponse<AgentRunListDto>>, ApiError> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let filter = AgentRunFilter {
        status: query.status.filter(|s| !s.trim().is_empty()),
        page,
        page_size,
    };
    let (items, total) = state
        .monitor
        .list(&context.user, filter)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        AgentRunListDto {
            items: items.into_iter().map(to_dto).collect(),
            total,
            page,
            page_size,
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn agent_run_stats(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<AgentRunStatsDto>>, ApiError> {
    let stats = state
        .monitor
        .stats(&context.user)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        AgentRunStatsDto {
            total: stats.total,
            success: stats.success,
            failed: stats.failed,
            running: stats.running,
            avg_cost_ms: stats.avg_cost_ms,
            total_tokens: stats.total_tokens,
            intents: stats
                .intents
                .into_iter()
                .map(|i| IntentCountDto {
                    name: i.name,
                    count: i.count,
                })
                .collect(),
            engine_configured: state.config.ai_configured(),
        },
        &request_id,
        "请求成功",
    )))
}

pub async fn get_agent_run(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<AgentRunDetailDto>>, ApiError> {
    let (record, events) = state
        .monitor
        .detail(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    let node_stats = record.node_stats.clone();
    Ok(Json(ApiResponse::ok(
        AgentRunDetailDto {
            run: to_dto(record),
            events: events
                .into_iter()
                .map(|e| NodeEventDto {
                    node: e.node,
                    label: e.label,
                    status: e.status,
                    cost_ms: e.cost_ms,
                    detail: e.detail,
                })
                .collect(),
            node_stats,
        },
        &request_id,
        "请求成功",
    )))
}

/// `DELETE /admin/agent-runs/{id}`：删除单条运行记录。
pub async fn delete_agent_run(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    state
        .monitor
        .delete(&context.user, id)
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "运行记录已删除")))
}

/// `DELETE /admin/agent-runs`：清空运行记录（`?status=failed` 只清该状态）。
pub async fn clear_agent_runs(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Query(query): Query<ClearRunsQuery>,
) -> Result<Json<ApiResponse<ClearRunsDto>>, ApiError> {
    let status = query.status.filter(|s| !s.trim().is_empty());
    let deleted = state
        .monitor
        .clear(&context.user, status.as_deref())
        .await
        .map_err(|e| e.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        ClearRunsDto { deleted },
        &request_id,
        "运行记录已清空",
    )))
}

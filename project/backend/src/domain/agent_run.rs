//! 智能体运行记录领域模型与仓储端口。
//!
//! 数据来源：`agent_runs`（由 AI 引擎写入，Rust 侧只读）+ `users` / `chat_sessions`。
//! 当前 AI 引擎尚未接入，表为空属于**真实状态**；本模块提供只读查询，
//! 引擎落地后无需改动即可出数据。
//!
//! `node_stats` 为 JSONB，兼容两种形状：
//! 1. 数组：`[{"node":"supervisor","status":"ok","cost_ms":120,"detail":"…"}]`
//! 2. 对象：`{"supervisor":{"status":"ok","cost_ms":120}}`

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 一次智能体运行。
#[derive(Debug, Clone)]
pub struct AgentRunRecord {
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub thread_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    /// 发起人账号名（LEFT JOIN users，账号删除后为空）。
    pub user_name: Option<String>,
    pub intent: Option<String>,
    pub graph_version: Option<String>,
    pub node_stats: Value,
    pub total_tokens: i32,
    pub total_cost_ms: i32,
    /// `running` / `success` / `failed`
    pub status: String,
    pub created_at: DateTime<Utc>,
}

/// 节点事件（由 `node_stats` 解析而来，供时间线渲染）。
#[derive(Debug, Clone)]
pub struct NodeEvent {
    pub node: String,
    /// 引擎写入的中文节点名（如「意图识别」）；旧数据缺失时回退到 `node`。
    pub label: Option<String>,
    pub status: String,
    pub cost_ms: i64,
    pub detail: Option<String>,
}

/// 运行记录过滤。
#[derive(Debug, Clone, Default)]
pub struct AgentRunFilter {
    pub status: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// 运行概览统计。
#[derive(Debug, Clone, Default)]
pub struct AgentRunStats {
    pub total: i64,
    pub success: i64,
    pub failed: i64,
    pub running: i64,
    /// 平均耗时（毫秒，仅统计已结束的运行）
    pub avg_cost_ms: i64,
    pub total_tokens: i64,
    /// 意图分布（Top 10）
    pub intents: Vec<CountItem>,
}

/// 通用「名称 + 计数」。
#[derive(Debug, Clone)]
pub struct CountItem {
    pub name: String,
    pub count: i64,
}

/// 运行记录仓储端口。
#[async_trait::async_trait]
pub trait AgentRunRepo: Send + Sync {
    async fn list(&self, filter: &AgentRunFilter) -> RepoResult<Vec<AgentRunRecord>>;
    async fn count(&self, filter: &AgentRunFilter) -> RepoResult<i64>;
    async fn find(&self, id: Uuid) -> RepoResult<Option<AgentRunRecord>>;
    async fn stats(&self) -> RepoResult<AgentRunStats>;
    /// 删除单条运行记录；返回是否真的删了。
    async fn delete(&self, id: Uuid) -> RepoResult<bool>;
    /// 清空运行记录；`status` 非空时只清该状态，返回删除条数。
    async fn clear(&self, status: Option<&str>) -> RepoResult<u64>;
}

/// 把 `node_stats` 宽松解析为节点事件列表。
///
/// 形状不固定时**不报错**，只跳过无法识别的条目——监控页不应该因为一条脏数据整页挂掉。
pub fn parse_node_stats(value: &Value) -> Vec<NodeEvent> {
    let mut out = Vec::new();
    match value {
        Value::Array(items) => {
            for item in items {
                if let Some(evt) = event_from_object(item) {
                    out.push(evt);
                }
            }
        }
        Value::Object(map) => {
            for (node, payload) in map {
                let mut evt = event_from_object(payload).unwrap_or(NodeEvent {
                    node: node.clone(),
                    label: None,
                    status: "ok".to_string(),
                    cost_ms: 0,
                    detail: None,
                });
                if evt.node.is_empty() {
                    evt.node = node.clone();
                }
                out.push(evt);
            }
        }
        _ => {}
    }
    out
}

fn event_from_object(value: &Value) -> Option<NodeEvent> {
    let obj = value.as_object()?;
    let node = obj
        .get("node")
        .or_else(|| obj.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let label = obj
        .get("label")
        .and_then(Value::as_str)
        .map(|s| s.to_string());
    let status = obj
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("ok")
        .to_string();
    // 引擎字段为 elapsed_ms；兼容早期 cost_ms / duration_ms。
    let cost_ms = obj
        .get("cost_ms")
        .or_else(|| obj.get("elapsed_ms"))
        .or_else(|| obj.get("duration_ms"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let detail = obj.get("detail").map(detail_to_string);
    Some(NodeEvent {
        node,
        label,
        status,
        cost_ms,
        detail,
    })
}

/// `detail` 兼容三种形状：字符串直接用；对象拼成 `key: value` 摘要；
/// 其它标量转字符串。监控时间线不因结构化 detail 而丢信息。
fn detail_to_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Object(map) => {
            let pairs: Vec<String> = map
                .iter()
                .map(|(k, v)| match v {
                    Value::String(s) => format!("{k}: {s}"),
                    other => format!("{k}: {other}"),
                })
                .collect();
            pairs.join(" · ")
        }
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_array_shape() {
        let value = json!([
            {"node": "supervisor", "status": "ok", "cost_ms": 120, "detail": "意图：求职咨询"},
            {"node": "responder", "status": "ok", "duration_ms": 380}
        ]);
        let events = parse_node_stats(&value);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].node, "supervisor");
        assert_eq!(events[1].cost_ms, 380);
    }

    #[test]
    fn parses_engine_shape_with_label_and_elapsed() {
        let value = json!([
            {"seq": 3, "node": "router", "label": "意图识别", "status": "end",
             "elapsed_ms": 12, "detail": {"route": "career", "reason": "命中领域关键词：岗位"}},
            {"seq": 8, "node": "web_search", "label": "联网搜索", "status": "end",
             "elapsed_ms": 1126, "detail": {"hits": 4, "provider": "doubao"}}
        ]);
        let events = parse_node_stats(&value);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].label.as_deref(), Some("意图识别"));
        assert_eq!(events[0].cost_ms, 12);
        // 键顺序由 serde_json 决定，这里只断言两端信息都在
        let detail = events[0].detail.as_deref().unwrap_or_default();
        assert!(detail.contains("route: career"), "detail = {detail}");
        assert!(
            detail.contains("reason: 命中领域关键词：岗位"),
            "detail = {detail}"
        );
        assert_eq!(
            events[1].detail.as_deref(),
            Some("hits: 4 · provider: doubao")
        );
    }

    #[test]
    fn parses_object_shape_and_skips_garbage() {
        let value = json!({
            "supervisor": {"status": "ok", "cost_ms": 90},
            "tools": {"status": "failed", "cost_ms": 40, "detail": "回调超时"},
            "broken": "not-an-object"
        });
        let events = parse_node_stats(&value);
        assert_eq!(events.len(), 3);
        assert!(
            events
                .iter()
                .any(|e| e.node == "tools" && e.status == "failed")
        );
    }

    #[test]
    fn non_json_shapes_yield_empty() {
        assert!(parse_node_stats(&json!(null)).is_empty());
        assert!(parse_node_stats(&json!("text")).is_empty());
    }
}

//! 内网工具接口：供 Python AI 服务回调（服务令牌鉴权，不走用户令牌）。
//!
//! 为什么单独开一条：Python 侧"不碰业务表"，检索必须回 Rust 复用同一套
//! pgvector / 关键词兜底逻辑（见 docs/rebuild/07-知识库与RAG.md §7）。
//! 安全边界：
//! - 未配置 `INTERNAL_TOKEN` 时接口整体 **503**（默认关闭，不裸奔）；
//! - 令牌比较用等长异或，避免早退泄露前缀；
//! - 只检索**已发布**语料，草稿永远不会进模型上下文。

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::domain::knowledge::RetrievalQuery;
use crate::error::{ApiError, AppError, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct RagBody {
    pub query: String,
    pub limit: Option<usize>,
}

/// 等长异或比较：不因首个不同字节提前返回。
fn token_matches(provided: &str, expected: &str) -> bool {
    let (left, right) = (provided.as_bytes(), expected.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

/// `POST /internal/tools/rag`
pub async fn rag_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RagBody>,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    let expected = state.config.internal_token.trim();
    if expected.is_empty() {
        return Err(
            AppError::service_unavailable("内网接口未启用（未配置 INTERNAL_TOKEN）")
                .into_api(request_id),
        );
    }
    let provided = headers
        .get("x-internal-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if !token_matches(provided, expected) {
        return Err(AppError::unauthorized("内网令牌无效").into_api(request_id));
    }

    let query_text = body.query.trim();
    if query_text.is_empty() || query_text.chars().count() > 500 {
        return Err(AppError::validation("检索内容长度必须在 1..=500").into_api(request_id));
    }

    let outcome = state
        .knowledge
        .search_internal(RetrievalQuery {
            text: query_text.to_string(),
            limit: body.limit.unwrap_or(5).clamp(1, 10),
            categories: Vec::new(),
            include_unpublished: false,
        })
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let hits: Vec<Value> = outcome
        .hits
        .into_iter()
        .map(|hit| {
            json!({
                "chunk_id": hit.chunk_id.to_string(),
                "document_id": hit.document_id.to_string(),
                "document_title": hit.document_title,
                "category": hit.category,
                "source_type": hit.source_type,
                "heading_path": hit.heading_path,
                "excerpt": hit.excerpt,
                "score": hit.score,
            })
        })
        .collect();

    Ok(Json(json!({
        "data": {
            "hits": hits,
            "mode": outcome.mode.as_str(),
            "took_ms": outcome.took_ms,
            "vector_ready": outcome.vector_ready,
        },
        "request_id": request_id.as_str(),
    })))
}

#[cfg(test)]
mod tests {
    use super::token_matches;

    #[test]
    fn token_compare_requires_exact_match() {
        assert!(token_matches("abc", "abc"));
        assert!(!token_matches("abc", "abd"));
        assert!(!token_matches("abc", "ab"));
    }
}

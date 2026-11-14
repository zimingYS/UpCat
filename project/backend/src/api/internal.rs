//! 内网工具接口：供 Python AI 服务回调（服务令牌鉴权，不走用户令牌）。
//!
//! 为什么单独开一条：Python 侧"不碰业务表"，检索必须回 Rust 复用同一套
//! pgvector / 关键词兜底逻辑（见 docs/rebuild/07-知识库与RAG.md §7）。
//! 安全边界：
//! - 未配置 `INTERNAL_TOKEN` 时接口整体 **503**（默认关闭，不裸奔）；
//! - 令牌比较用等长异或，避免早退泄露前缀；
//! - 只检索**已发布**语料，草稿永远不会进模型上下文。

use axum::Json;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::application::ai_tools::AiToolService;
use crate::application::context_token::{self, ContextClaims};
use crate::domain::knowledge::RetrievalQuery;
use crate::error::{ApiError, AppError, RequestId};
use crate::state::AppState;

/// 密钥类别查询参数；缺省按 `search`（兼容旧的 `/internal/tools/search-key`）。
#[derive(Debug, Deserialize)]
pub struct ApiKeyQuery {
    #[serde(default)]
    pub kind: Option<String>,
}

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

/// 内网接口鉴权：未配置令牌 → 503（默认关闭，不裸奔）；不匹配 → 401。
fn authorize(
    state: &AppState,
    headers: &HeaderMap,
    request_id: &RequestId,
) -> Result<(), ApiError> {
    let expected = state.config.internal_token.trim();
    if expected.is_empty() {
        return Err(
            AppError::service_unavailable("内网接口未启用（未配置 INTERNAL_TOKEN）")
                .into_api(request_id.clone()),
        );
    }
    let provided = headers
        .get("x-internal-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if !token_matches(provided, expected) {
        return Err(AppError::unauthorized("内网令牌无效").into_api(request_id.clone()));
    }
    Ok(())
}

/// `POST /internal/tools/rag`
pub async fn rag_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RagBody>,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    authorize(&state, &headers, &request_id)?;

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

/// `POST /internal/tools/schools`
///
/// AI 服务的「院校库检索」节点回调：按提问文本在院校名上做 word_similarity，
/// 命中即返回院校 + 最近录取位次/分数摘要，供模型回答分数线、层次对比类问题。
pub async fn school_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RagBody>,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    authorize(&state, &headers, &request_id)?;

    let query_text = body.query.trim();
    if query_text.chars().count() > 500 {
        return Err(AppError::validation("检索内容长度必须在 1..=500").into_api(request_id));
    }

    let hits = state
        .institution
        .search_internal(query_text, body.limit.unwrap_or(5))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let items: Vec<Value> = hits
        .into_iter()
        .map(|hit| {
            json!({
                "institution_id": hit.institution_id.to_string(),
                "name": hit.name,
                "level": hit.level,
                "province": hit.province,
                "city": hit.city,
                "score": hit.score,
                "min_rank": hit.min_rank,
                "min_rank_year": hit.min_rank_year,
                "latest_major": hit.latest_major,
                "latest_exam_type": hit.latest_exam_type,
                "latest_year": hit.latest_year,
                "latest_min_score": hit.latest_min_score,
            })
        })
        .collect();

    Ok(Json(json!({
        "data": {
            "hits": items,
            "count": items.len(),
        },
        "request_id": request_id.as_str(),
    })))
}

/// 个人上下文工具入参：`query` 可选（岗位匹配用），`limit` 为注入上限。
#[derive(Debug, Deserialize)]
pub struct ToolBody {
    #[serde(default)]
    pub query: Option<String>,
    pub limit: Option<usize>,
}

/// 校验用户上下文令牌并解出 `uid`/`roles`。
///
/// 这是 L2 个人数据工具的唯一身份来源：**body 里的任何用户标识都不被采信**。
fn authorize_context(
    state: &AppState,
    headers: &HeaderMap,
    request_id: &RequestId,
) -> Result<ContextClaims, ApiError> {
    let secret = state.config.internal_token.trim();
    if secret.is_empty() {
        return Err(
            AppError::service_unavailable("用户上下文令牌未启用（未配置 INTERNAL_TOKEN）")
                .into_api(request_id.clone()),
        );
    }
    let token = headers
        .get("x-context-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    context_token::verify(secret, token).map_err(|err| {
        tracing::warn!(reason = err.as_str(), "上下文令牌被拒绝");
        AppError::unauthorized("用户上下文令牌无效或已过期").into_api(request_id.clone())
    })
}

fn parse_uid(claims: &ContextClaims, request_id: &RequestId) -> Result<Uuid, ApiError> {
    Uuid::parse_str(&claims.uid).map_err(|_| {
        AppError::unauthorized("上下文令牌中的用户标识非法").into_api(request_id.clone())
    })
}

/// 把画像压成一行摘要（模型上下文用，字段顺序固定）。
fn profile_summary(profile: &crate::application::ai_tools::ProfileContext) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(major) = profile.major.as_deref().filter(|v| !v.is_empty()) {
        parts.push(major.to_string());
    }
    if let Some(grade) = profile.grade.as_deref().filter(|v| !v.is_empty()) {
        parts.push(format!("{grade} 级"));
    }
    if let Some(gpa) = profile.gpa {
        parts.push(format!("GPA {gpa:.2}"));
    }
    if let Some(goal) = profile.goal_direction.as_deref().filter(|v| !v.is_empty()) {
        parts.push(format!("目标方向：{goal}"));
    }
    if !profile.skills.is_empty() {
        parts.push(format!("技能：{}", profile.skills.join("、")));
    }
    if parts.is_empty() {
        "档案信息尚未完善".to_string()
    } else {
        parts.join(" · ")
    }
}

/// `POST /internal/tools/profile_context`
///
/// L2 个人上下文：学生画像（年级/专业/GPA/目标方向/技能标签）。
/// 让 career/study/job 意图的回答自动个性化，不必反复追问背景。
pub async fn profile_context(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_body): Json<ToolBody>,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    authorize(&state, &headers, &request_id)?;
    let claims = authorize_context(&state, &headers, &request_id)?;
    let uid = parse_uid(&claims, &request_id)?;

    let begin = std::time::Instant::now();
    let tools = AiToolService::new(state.db.clone());
    let found = tools
        .profile_context(uid)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let took_ms = begin.elapsed().as_millis() as u64;

    let hits: Vec<Value> = match found.as_ref() {
        Some(profile) => vec![json!({
            "category": "profile",
            "title": if profile.display_name.is_empty() { "我的档案" } else { &profile.display_name },
            "snippet": profile_summary(profile),
            "display_name": profile.display_name,
            "college": profile.college,
            "major": profile.major,
            "grade": profile.grade,
            "class_name": profile.class_name,
            "gpa": profile.gpa,
            "goal_direction": profile.goal_direction,
            "skills": profile.skills,
            "tool": "profile_context",
            "scope": "self",
        })],
        None => Vec::new(),
    };

    Ok(Json(json!({
        "data": {
            "hits": hits,
            "meta": {
                "count": hits.len(),
                "ms": took_ms,
                "degraded": false,
                "tool": "profile_context",
                "scope": "self",
            },
        },
        "request_id": request_id.as_str(),
    })))
}

/// `POST /internal/tools/job_match`
///
/// L2 个人上下文：以学生技能标签为基准给在招职位打分，返回匹配分/命中技能/待补技能。
pub async fn job_match(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ToolBody>,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    authorize(&state, &headers, &request_id)?;
    let claims = authorize_context(&state, &headers, &request_id)?;
    let uid = parse_uid(&claims, &request_id)?;

    let begin = std::time::Instant::now();
    let tools = AiToolService::new(state.db.clone());
    let items = tools
        .job_match(uid, body.query.as_deref(), body.limit.unwrap_or(3))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    let took_ms = begin.elapsed().as_millis() as u64;

    let hits: Vec<Value> = items
        .iter()
        .map(|hit| {
            let snippet = format!(
                "匹配分 {}｜命中技能：{}｜待补技能：{}",
                hit.match_score,
                if hit.hit_skills.is_empty() {
                    "—".to_string()
                } else {
                    hit.hit_skills.join("、")
                },
                if hit.missing_skills.is_empty() {
                    "无".to_string()
                } else {
                    hit.missing_skills.join("、")
                }
            );
            json!({
                "category": "job",
                "title": format!("{} · {}", hit.company, hit.title),
                "snippet": snippet,
                "job_id": hit.job_id,
                "company": hit.company,
                "job_title": hit.title,
                "location": hit.location,
                "salary": hit.salary,
                "degree_required": hit.degree_required,
                "deadline": hit.deadline,
                "match_score": hit.match_score,
                "hit_skills": hit.hit_skills,
                "missing_skills": hit.missing_skills,
                "tool": "job_match",
                "scope": "self",
            })
        })
        .collect();

    Ok(Json(json!({
        "data": {
            "hits": hits,
            "meta": {
                "count": hits.len(),
                "ms": took_ms,
                "degraded": false,
                "tool": "job_match",
                "scope": "self",
            },
        },
        "request_id": request_id.as_str(),
    })))
}

/// `GET /internal/tools/api-key?kind=llm|embedding|search`
///
/// 运行时密钥**以管理端为准**：Python 侧（对话、联网搜索）与 Rust 侧（向量化）
/// 都按需回查这里（各自带 TTL 缓存），后台换 key 就立即生效，不必重启容器。
/// 未配置时 `key` 为 `null`，调用方据此回退环境变量或降级。
pub async fn api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ApiKeyQuery>,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    authorize(&state, &headers, &request_id)?;

    let kind = query
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("search")
        .to_string();

    let found = state
        .api_key
        .key_for_kind(&kind, &state.config)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let (provider, key) = found.unwrap_or_default();
    let configured = !key.is_empty();
    Ok(Json(json!({
        "data": {
            "kind": kind,
            "provider": provider,
            "key": if configured { Value::String(key) } else { Value::Null },
            "configured": configured,
        },
        "request_id": request_id.as_str(),
    })))
}

/// `GET /internal/tools/prompts`
///
/// 把管理端**已启用**的提示词片段下发给 AI 服务（60s 缓存）。
/// 只回启用项：停用即意味着「代码内置默认重新生效」，调用方无需判断 `enabled`。
pub async fn prompts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let request_id = RequestId::generate();
    authorize(&state, &headers, &request_id)?;

    let items = state
        .prompt
        .enabled()
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let prompts: Vec<Value> = items
        .into_iter()
        .map(|item| {
            json!({
                "slug": item.slug,
                "title": item.title,
                "category": item.category,
                "content": item.content,
                "sort_order": item.sort_order,
                "updated_at": item.updated_at.to_rfc3339(),
            })
        })
        .collect();

    let count = prompts.len();
    Ok(Json(json!({
        "data": {
            "prompts": prompts,
            "count": count,
            "fetched_at": chrono::Utc::now().to_rfc3339(),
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

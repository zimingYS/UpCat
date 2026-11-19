//! 鉴权中间件与当前用户上下文。
//!
//! 受保护路由统一鉴权：解析 `Authorization: Bearer` → 校验会话 → 注入可信
//! `AuthContext`。身份一律来自服务端认证上下文，不信任请求体/查询参数。

use axum::extract::{FromRequestParts, Request, State};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::domain::user::{CurrentUser, Profile};
use crate::error::{ApiError, AppError, RequestId};
use crate::state::AppState;

/// 已认证上下文：当前用户 + 可选资料；由鉴权中间件注入请求扩展。
#[derive(Clone)]
pub struct AuthContext {
    pub user: CurrentUser,
    pub profile: Option<Profile>,
}

/// 原始访问令牌（登出用）；由鉴权中间件注入。
#[derive(Clone)]
pub struct AccessToken(pub String);

impl<S> FromRequestParts<S> for AuthContext
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let request_id = parts
            .extensions
            .get::<RequestId>()
            .cloned()
            .unwrap_or_else(RequestId::generate);
        parts
            .extensions
            .get::<AuthContext>()
            .cloned()
            .ok_or_else(|| AppError::unauthorized("未认证").into_api(request_id))
    }
}

/// 鉴权中间件：有效则注入 `AuthContext`/`AccessToken`，否则返回统一 401 包络。
pub async fn auth_guard(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_else(RequestId::generate);

    let token = match bearer_token(request.headers()) {
        Some(token) => token.to_string(),
        None => {
            return AppError::unauthorized("缺少访问令牌")
                .into_api(request_id)
                .into_response();
        }
    };

    match state.auth.current_user(&token).await {
        Ok((user, profile)) => {
            request
                .extensions_mut()
                .insert(AuthContext { user, profile });
            request.extensions_mut().insert(AccessToken(token));
            next.run(request).await
        }
        Err(err) => err.into_api(request_id).into_response(),
    }
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    let token = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))?
        .trim();
    if token.is_empty() { None } else { Some(token) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_token_parsing() {
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::AUTHORIZATION,
            "Bearer abc123".parse().unwrap(),
        );
        assert_eq!(bearer_token(&headers), Some("abc123"));
    }

    #[test]
    fn missing_or_empty_bearer_is_none() {
        let mut headers = HeaderMap::new();
        assert_eq!(bearer_token(&headers), None);
        headers.insert(
            axum::http::header::AUTHORIZATION,
            "Bearer   ".parse().unwrap(),
        );
        assert_eq!(bearer_token(&headers), None);
    }
}

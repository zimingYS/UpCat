//! 公共中间件：请求追踪标识。

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;

use crate::error::RequestId;

/// 读取 `x-request-id`，合法则沿用、否则生成带 `req_` 前缀的 uuid v4；
/// 注入请求扩展供 Handler 读取，并在响应头回显。
pub async fn request_id(mut request: Request, next: Next) -> Response {
    let incoming = request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok());
    let request_id = RequestId::parse_or_generate(incoming);
    request.extensions_mut().insert(request_id.clone());

    let mut response = next.run(request).await;
    if let Ok(value) = HeaderValue::from_str(request_id.as_str()) {
        response.headers_mut().insert("x-request-id", value);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_valid_incoming_id() {
        let id = RequestId::parse_or_generate(Some("trace-001"));
        assert_eq!(id.as_str(), "trace-001");
    }

    #[test]
    fn replaces_invalid_incoming_id() {
        let id = RequestId::parse_or_generate(Some("bad id !"));
        assert_ne!(id.as_str(), "bad id !");
    }
}

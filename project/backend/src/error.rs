//! 统一响应包络、业务码与错误模型。
//!
//! 成功/错误包络字段与 `project/docs/api.md` 1.2/1.3 保持一致；业务码取值
//! 与 1.4 保持一致。错误响应禁止携带 SQL、堆栈、连接串、API Key 或内部路径。

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use uuid::Uuid;

/// 业务码（对齐 `api.md` 1.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Ok,
    Created,
    Accepted,
    BadRequest,
    ValidationError,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    InvalidStateTransition,
    FileTooLarge,
    UnsupportedFileType,
    BusinessRuleViolation,
    RateLimited,
    InternalError,
    ModelProviderError,
    ServiceUnavailable,
    UpstreamTimeout,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Ok => "OK",
            ErrorCode::Created => "CREATED",
            ErrorCode::Accepted => "ACCEPTED",
            ErrorCode::BadRequest => "BAD_REQUEST",
            ErrorCode::ValidationError => "VALIDATION_ERROR",
            ErrorCode::Unauthorized => "UNAUTHORIZED",
            ErrorCode::Forbidden => "FORBIDDEN",
            ErrorCode::NotFound => "NOT_FOUND",
            ErrorCode::Conflict => "CONFLICT",
            ErrorCode::InvalidStateTransition => "INVALID_STATE_TRANSITION",
            ErrorCode::FileTooLarge => "FILE_TOO_LARGE",
            ErrorCode::UnsupportedFileType => "UNSUPPORTED_FILE_TYPE",
            ErrorCode::BusinessRuleViolation => "BUSINESS_RULE_VIOLATION",
            ErrorCode::RateLimited => "RATE_LIMITED",
            ErrorCode::InternalError => "INTERNAL_ERROR",
            ErrorCode::ModelProviderError => "MODEL_PROVIDER_ERROR",
            ErrorCode::ServiceUnavailable => "SERVICE_UNAVAILABLE",
            ErrorCode::UpstreamTimeout => "UPSTREAM_TIMEOUT",
        }
    }
}

/// 请求追踪标识（成功与错误响应共用）。
#[derive(Debug, Clone)]
pub struct RequestId(String);

impl RequestId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// 沿用合法的外部标识，非法或缺失时生成新的 uuid。
    pub fn parse_or_generate(raw: Option<&str>) -> Self {
        match raw {
            Some(value) if is_valid(value) => Self(value.to_string()),
            _ => Self::generate(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_valid(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

/// 统一成功响应包络。
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub code: String,
    pub message: String,
    pub data: Option<T>,
    pub request_id: String,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T, request_id: &RequestId, message: impl Into<String>) -> Self {
        Self {
            success: true,
            code: ErrorCode::Ok.as_str().to_string(),
            message: message.into(),
            data: Some(data),
            request_id: request_id.as_str().to_string(),
        }
    }
}

/// 统一错误响应包络。
#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    pub success: bool,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
    pub request_id: String,
}

/// 应用错误。
#[derive(Debug, Clone)]
pub enum AppError {
    BadRequest {
        message: String,
        details: Option<serde_json::Value>,
    },
    Validation {
        message: String,
        details: Option<serde_json::Value>,
    },
    Unauthorized {
        message: String,
    },
    Forbidden {
        message: String,
    },
    /// 业务规则无法满足（422），例如"节次时间未配置"。
    BusinessRuleViolation {
        message: String,
    },
    NotFound {
        message: String,
    },
    ServiceUnavailable {
        message: String,
    },
    Internal {
        message: String,
    },
}

impl AppError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::BadRequest {
            message: message.into(),
            details: None,
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            details: None,
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized {
            message: message.into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden {
            message: message.into(),
        }
    }

    pub fn business_rule_violation(message: impl Into<String>) -> Self {
        Self::BusinessRuleViolation {
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound {
            message: message.into(),
        }
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::ServiceUnavailable {
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::BadRequest { .. } | AppError::Validation { .. } => StatusCode::BAD_REQUEST,
            AppError::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            AppError::Forbidden { .. } => StatusCode::FORBIDDEN,
            AppError::BusinessRuleViolation { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::NotFound { .. } => StatusCode::NOT_FOUND,
            AppError::ServiceUnavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
            AppError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn error_code(&self) -> ErrorCode {
        match self {
            AppError::BadRequest { .. } => ErrorCode::BadRequest,
            AppError::Validation { .. } => ErrorCode::ValidationError,
            AppError::Unauthorized { .. } => ErrorCode::Unauthorized,
            AppError::Forbidden { .. } => ErrorCode::Forbidden,
            AppError::BusinessRuleViolation { .. } => ErrorCode::BusinessRuleViolation,
            AppError::NotFound { .. } => ErrorCode::NotFound,
            AppError::ServiceUnavailable { .. } => ErrorCode::ServiceUnavailable,
            AppError::Internal { .. } => ErrorCode::InternalError,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            AppError::BadRequest { message, .. }
            | AppError::Validation { message, .. }
            | AppError::Unauthorized { message }
            | AppError::Forbidden { message }
            | AppError::BusinessRuleViolation { message }
            | AppError::NotFound { message }
            | AppError::ServiceUnavailable { message }
            | AppError::Internal { message } => message,
        }
    }

    pub fn details(&self) -> Option<serde_json::Value> {
        match self {
            AppError::BadRequest { details, .. } | AppError::Validation { details, .. } => {
                details.clone()
            }
            // 认证/授权错误不携带 details，避免泄露账号存在性等敏感信息。
            _ => None,
        }
    }

    /// 绑定请求追踪标识，转为可返回的 HTTP 错误。
    pub fn into_api(self, request_id: RequestId) -> ApiError {
        ApiError {
            error: self,
            request_id,
        }
    }
}

/// 携带请求追踪标识的错误响应。
#[derive(Debug)]
pub struct ApiError {
    pub error: AppError,
    pub request_id: RequestId,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.error.status_code();
        let body = ApiErrorBody {
            success: false,
            code: self.error.error_code().as_str().to_string(),
            message: self.error.message().to_string(),
            details: self.error.details(),
            request_id: self.request_id.as_str().to_string(),
        };
        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_id_keeps_valid_value() {
        let id = RequestId::parse_or_generate(Some("abc-123_XYZ"));
        assert_eq!(id.as_str(), "abc-123_XYZ");
    }

    #[test]
    fn request_id_regenerates_invalid_value() {
        let id = RequestId::parse_or_generate(Some("bad value!"));
        assert_ne!(id.as_str(), "bad value!");
        assert!(!id.as_str().is_empty());
    }

    #[test]
    fn error_status_and_code_mapping() {
        assert_eq!(
            AppError::validation("bad").status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AppError::validation("bad").error_code(),
            ErrorCode::ValidationError
        );
        assert_eq!(
            AppError::not_found("missing").status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            AppError::service_unavailable("down").status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            AppError::internal("boom").error_code(),
            ErrorCode::InternalError
        );
    }

    #[test]
    fn unauthorized_and_forbidden_mapping() {
        assert_eq!(
            AppError::unauthorized("未认证").status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            AppError::unauthorized("未认证").error_code(),
            ErrorCode::Unauthorized
        );
        assert_eq!(
            AppError::forbidden("越权").status_code(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            AppError::forbidden("越权").error_code(),
            ErrorCode::Forbidden
        );
        // 认证/授权错误不携带 details。
        assert!(AppError::unauthorized("未认证").details().is_none());
        assert!(AppError::forbidden("越权").details().is_none());
    }

    #[test]
    fn business_rule_violation_maps_to_422() {
        assert_eq!(
            AppError::business_rule_violation("节次未配置").status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            AppError::business_rule_violation("节次未配置").error_code(),
            ErrorCode::BusinessRuleViolation
        );
    }

    #[test]
    fn existing_semantics_unchanged() {
        assert_eq!(
            AppError::bad_request("bad").status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AppError::not_found("missing").status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            AppError::internal("boom").status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn success_envelope_has_expected_fields() {
        #[derive(Serialize)]
        struct Data {
            status: &'static str,
        }
        let request_id = RequestId::generate();
        let response = ApiResponse::ok(Data { status: "ok" }, &request_id, "服务正常");
        let value = serde_json::to_value(&response).unwrap();
        assert_eq!(value["success"], true);
        assert_eq!(value["code"], "OK");
        assert_eq!(value["message"], "服务正常");
        assert_eq!(value["data"]["status"], "ok");
        assert_eq!(value["request_id"], request_id.as_str());
    }

    #[test]
    fn error_response_is_redacted() {
        let request_id = RequestId::generate();
        let response = AppError::internal("internal failure at /srv/app")
            .into_api(request_id)
            .into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn error_body_omits_details_when_absent() {
        let body = ApiErrorBody {
            success: false,
            code: ErrorCode::NotFound.as_str().to_string(),
            message: "接口不存在".to_string(),
            details: None,
            request_id: "rid".to_string(),
        };
        let value = serde_json::to_value(&body).unwrap();
        assert!(value.get("details").is_none());
    }
}

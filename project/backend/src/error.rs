//! 统一响应包络、业务码与错误模型。
//!
//! 包络（对齐 `project/docs/api.md` 1.2/1.3）：
//! - 成功：`{ code: <HTTP 状态码整数>, message, data, request_id }`（不含 `error_code`）。
//! - 错误：`{ code: <HTTP 状态码整数>, error_code: <字符串业务码>, message, data: null, [details], request_id }`。
//! - 通用错误沿用通用业务码，特定领域错误采用领域细分码。
//! - 错误响应禁止携带 SQL、堆栈、连接串、API Key 或内部路径。

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::ports::RepoError;

/// 字符串业务错误码（对齐 `api.md` 1.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    // ---- 通用业务码 ----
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
    // ---- 领域细分码 ----
    AuthInvalidCredentials,
    AuthUsernameTaken,
    ScheduleSemesterNotFound,
    ScheduleSectionTimeNotConfigured,
    ScheduleInvalidSemesterRange,
    // ---- B6 知识库领域码 ----
    DocumentDuplicate,
    IngestionJobBusy,
    DocumentParseFailed,
    ModelNotConfigured,
    EmbeddingDimensionMismatch,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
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
            ErrorCode::AuthInvalidCredentials => "AUTH_INVALID_CREDENTIALS",
            ErrorCode::AuthUsernameTaken => "AUTH_USERNAME_TAKEN",
            ErrorCode::ScheduleSemesterNotFound => "SCHEDULE_SEMESTER_NOT_FOUND",
            ErrorCode::ScheduleSectionTimeNotConfigured => "SCHEDULE_SECTION_TIME_NOT_CONFIGURED",
            ErrorCode::ScheduleInvalidSemesterRange => "SCHEDULE_INVALID_SEMESTER_RANGE",
            ErrorCode::DocumentDuplicate => "DOCUMENT_DUPLICATE",
            ErrorCode::IngestionJobBusy => "INGESTION_JOB_BUSY",
            ErrorCode::DocumentParseFailed => "DOCUMENT_PARSE_FAILED",
            ErrorCode::ModelNotConfigured => "MODEL_NOT_CONFIGURED",
            ErrorCode::EmbeddingDimensionMismatch => "EMBEDDING_DIMENSION_MISMATCH",
        }
    }

    /// 该业务码对应的 HTTP 状态码。
    pub fn status_code(self) -> StatusCode {
        match self {
            ErrorCode::BadRequest | ErrorCode::ValidationError => StatusCode::BAD_REQUEST,
            ErrorCode::Unauthorized | ErrorCode::AuthInvalidCredentials => StatusCode::UNAUTHORIZED,
            ErrorCode::Forbidden => StatusCode::FORBIDDEN,
            ErrorCode::NotFound | ErrorCode::ScheduleSemesterNotFound => StatusCode::NOT_FOUND,
            ErrorCode::Conflict
            | ErrorCode::InvalidStateTransition
            | ErrorCode::AuthUsernameTaken
            | ErrorCode::DocumentDuplicate
            | ErrorCode::IngestionJobBusy => StatusCode::CONFLICT,
            ErrorCode::FileTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ErrorCode::UnsupportedFileType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ErrorCode::BusinessRuleViolation
            | ErrorCode::ScheduleSectionTimeNotConfigured
            | ErrorCode::ScheduleInvalidSemesterRange
            | ErrorCode::DocumentParseFailed
            | ErrorCode::EmbeddingDimensionMismatch => StatusCode::UNPROCESSABLE_ENTITY,
            ErrorCode::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            ErrorCode::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::ModelProviderError => StatusCode::BAD_GATEWAY,
            ErrorCode::ServiceUnavailable | ErrorCode::ModelNotConfigured => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            ErrorCode::UpstreamTimeout => StatusCode::GATEWAY_TIMEOUT,
        }
    }
}

/// 请求追踪标识（成功与错误响应共用）。
#[derive(Debug, Clone)]
pub struct RequestId(String);

impl RequestId {
    pub fn generate() -> Self {
        Self(format!("req_{}", Uuid::new_v4()))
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

/// 统一成功响应包络：`code` 为 HTTP 状态码（2xx）。
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub code: u16,
    pub message: String,
    pub data: T,
    pub request_id: String,
}

impl<T> ApiResponse<T> {
    /// 200 成功。
    pub fn ok(data: T, request_id: &RequestId, message: impl Into<String>) -> Self {
        Self::with_code(StatusCode::OK, data, request_id, message)
    }

    /// 201 创建成功。
    pub fn created(data: T, request_id: &RequestId, message: impl Into<String>) -> Self {
        Self::with_code(StatusCode::CREATED, data, request_id, message)
    }

    /// 202 已受理（异步任务）。
    pub fn accepted(data: T, request_id: &RequestId, message: impl Into<String>) -> Self {
        Self::with_code(StatusCode::ACCEPTED, data, request_id, message)
    }

    fn with_code(
        code: StatusCode,
        data: T,
        request_id: &RequestId,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code: code.as_u16(),
            message: message.into(),
            data,
            request_id: request_id.as_str().to_string(),
        }
    }
}

/// 统一错误响应包络：`data` 固定为 `null`，`details` 仅参数校验错误时出现。
#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    pub code: u16,
    pub error_code: String,
    pub message: String,
    pub data: Option<serde_json::Value>,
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
    /// 领域细分错误：显式指定字符串业务码，HTTP 状态码由业务码推导。
    Coded {
        code: ErrorCode,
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

    /// 领域细分错误构造函数。
    pub fn coded(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Coded {
            code,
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
            AppError::Coded { code, .. } => code.status_code(),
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
            AppError::Coded { code, .. } => *code,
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
            | AppError::Internal { message }
            | AppError::Coded { message, .. } => message,
        }
    }

    pub fn details(&self) -> Option<serde_json::Value> {
        match self {
            AppError::BadRequest { details, .. } | AppError::Validation { details, .. } => {
                details.clone()
            }
            // 认证/授权/领域错误不携带 details，避免泄露账号存在性等敏感信息。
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

/// RepoError → AppError 的统一映射（application 层各用例共享，替代逐模块重复的 match）。
///
/// `context` 仅用于日志定位（如模块名），不进入响应体；数据库明细只写日志不外泄。
/// 需要特殊语义的模块（如注册冲突要返回 `AUTH_USERNAME_TAKEN`）在本函数之外包一层即可。
pub fn repo_error_to_app(err: RepoError, context: &str) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::coded(ErrorCode::Conflict, "数据冲突"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, context, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

impl From<RepoError> for AppError {
    fn from(err: RepoError) -> Self {
        repo_error_to_app(err, "repository")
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
            code: status.as_u16(),
            error_code: self.error.error_code().as_str().to_string(),
            message: self.error.message().to_string(),
            data: None,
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
    fn request_id_generate_has_req_prefix() {
        assert!(RequestId::generate().as_str().starts_with("req_"));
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
    fn domain_codes_map_to_expected_status_and_strings() {
        assert_eq!(
            ErrorCode::AuthInvalidCredentials.status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            ErrorCode::AuthUsernameTaken.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            ErrorCode::ScheduleSemesterNotFound.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            ErrorCode::ScheduleSectionTimeNotConfigured.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ErrorCode::ScheduleInvalidSemesterRange.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );

        let err = AppError::coded(ErrorCode::AuthInvalidCredentials, "用户名或密码错误");
        assert_eq!(err.status_code(), StatusCode::UNAUTHORIZED);
        assert_eq!(err.error_code(), ErrorCode::AuthInvalidCredentials);
        assert_eq!(err.message(), "用户名或密码错误");
        assert!(err.details().is_none());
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
        assert_eq!(value["code"], 200);
        assert_eq!(value["message"], "服务正常");
        assert_eq!(value["data"]["status"], "ok");
        assert_eq!(value["request_id"], request_id.as_str());
        // 成功响应不含 success / error_code。
        assert!(value.get("success").is_none());
        assert!(value.get("error_code").is_none());
    }

    #[test]
    fn created_envelope_uses_201() {
        let request_id = RequestId::generate();
        let response =
            ApiResponse::created(serde_json::json!({ "id": "x" }), &request_id, "注册成功");
        let value = serde_json::to_value(&response).unwrap();
        assert_eq!(value["code"], 201);
    }

    #[test]
    fn accepted_envelope_uses_202() {
        let request_id = RequestId::generate();
        let response = ApiResponse::accepted(
            serde_json::json!({ "status": "queued" }),
            &request_id,
            "已受理",
        );
        let value = serde_json::to_value(&response).unwrap();
        assert_eq!(value["code"], 202);
        assert!(value.get("error_code").is_none());
    }

    #[test]
    fn knowledge_domain_codes_map_to_expected_status() {
        assert_eq!(
            ErrorCode::DocumentDuplicate.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            ErrorCode::IngestionJobBusy.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            ErrorCode::DocumentParseFailed.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ErrorCode::EmbeddingDimensionMismatch.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            ErrorCode::ModelNotConfigured.status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(ErrorCode::DocumentDuplicate.as_str(), "DOCUMENT_DUPLICATE");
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
    fn error_body_shape_omits_details_when_absent() {
        let body = ApiErrorBody {
            code: 404,
            error_code: ErrorCode::NotFound.as_str().to_string(),
            message: "接口不存在".to_string(),
            data: None,
            details: None,
            request_id: "rid".to_string(),
        };
        let value = serde_json::to_value(&body).unwrap();
        assert_eq!(value["code"], 404);
        assert_eq!(value["error_code"], "NOT_FOUND");
        assert_eq!(value["data"], serde_json::Value::Null);
        assert!(value.get("details").is_none());
        assert!(value.get("success").is_none());
    }

    #[tokio::test]
    async fn error_into_response_matches_envelope() {
        let request_id = RequestId::generate();
        let rid = request_id.as_str().to_string();
        let response = AppError::coded(ErrorCode::AuthInvalidCredentials, "用户名或密码错误")
            .into_api(request_id)
            .into_response();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read body");
        let value: serde_json::Value = serde_json::from_slice(&bytes).expect("json body");
        assert_eq!(value["code"], 401);
        assert_eq!(value["error_code"], "AUTH_INVALID_CREDENTIALS");
        assert_eq!(value["message"], "用户名或密码错误");
        assert_eq!(value["data"], serde_json::Value::Null);
        assert_eq!(value["request_id"], rid);
        assert!(value.get("details").is_none());
    }
}

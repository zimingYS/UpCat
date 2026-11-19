//! 头像 API：内置头像库、自上传头像与 `/me/avatar` 设置。
//!
//! 安全边界：内置头像白名单编译期嵌入；上传头像按「user_id.jpg」落盘（storage 卷），
//! 读取端公开（`<img>` 无法携带 Bearer，UUID 文件名 + 512×512 JPEG 仅含用户自选内容）。

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Extension, Multipart, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::api::auth_middleware::AuthContext;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

/// 内置头像库：512×512 JPEG，编译期嵌入二进制（无需挂载 assets 目录）。
const PRESET_KEYS: [&str; 9] = [
    "av-01", "av-02", "av-03", "av-04", "av-05", "av-06", "av-07", "av-08", "av-09",
];

const PRESET_BYTES: [&[u8]; 9] = [
    include_bytes!("../../../assets/avatars/av-01.jpg"),
    include_bytes!("../../../assets/avatars/av-02.jpg"),
    include_bytes!("../../../assets/avatars/av-03.jpg"),
    include_bytes!("../../../assets/avatars/av-04.jpg"),
    include_bytes!("../../../assets/avatars/av-05.jpg"),
    include_bytes!("../../../assets/avatars/av-06.jpg"),
    include_bytes!("../../../assets/avatars/av-07.jpg"),
    include_bytes!("../../../assets/avatars/av-08.jpg"),
    include_bytes!("../../../assets/avatars/av-09.jpg"),
];

/// 上传头像大小上限：前端裁剪输出为 512×512 JPEG（约 ≤300KB），留裕量到 2MB。
const MAX_AVATAR_BYTES: usize = 2 * 1024 * 1024;

fn preset_url(key: &str) -> String {
    format!("/api/v1/avatars/presets/{key}.jpg")
}

/// `GET /api/v1/avatars/presets`（公开）：内置头像库列表。
#[derive(Debug, Serialize)]
pub struct PresetAvatar {
    pub key: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct PresetListData {
    pub items: Vec<PresetAvatar>,
    /// 规定的头像规格（前端裁剪输出一致）：宽高像素与格式。
    pub size: u32,
    pub format: &'static str,
}

pub async fn presets(
    Extension(request_id): Extension<RequestId>,
) -> Json<ApiResponse<PresetListData>> {
    let items = PRESET_KEYS
        .iter()
        .map(|key| PresetAvatar {
            key: (*key).to_string(),
            url: preset_url(key),
        })
        .collect();
    Json(ApiResponse::ok(
        PresetListData {
            items,
            size: 512,
            format: "JPEG",
        },
        &request_id,
        "请求成功",
    ))
}

/// `GET /api/v1/avatars/presets/{key}.jpg`（公开）：内置头像图片。
pub async fn preset_file(
    Extension(request_id): Extension<RequestId>,
    axum::extract::Path(key): axum::extract::Path<String>,
) -> Result<Response, ApiError> {
    // 兼容带 `.jpg` 后缀的路径形式
    let key = key.strip_suffix(".jpg").unwrap_or(&key);
    let idx = PRESET_KEYS
        .iter()
        .position(|k| *k == key)
        .ok_or_else(|| AppError::not_found("头像不存在").into_api(request_id))?;
    Ok(([(header::CONTENT_TYPE, "image/jpeg")], PRESET_BYTES[idx]).into_response())
}

/// `GET /api/v1/avatars/uploads/{file}`（公开）：读取上传头像。
pub async fn upload_file(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    axum::extract::Path(file): axum::extract::Path<String>,
) -> Result<Response, ApiError> {
    // 仅允许 user_id.jpg 形态（UUID + .jpg），杜绝路径拼接注入
    let stem = file.strip_suffix(".jpg").unwrap_or(&file);
    if uuid::Uuid::parse_str(stem).is_err() {
        return Err(AppError::not_found("头像不存在").into_api(request_id));
    }
    let key = format!("avatars/{file}");
    let bytes = state
        .storage
        .read(&key)
        .await
        .map_err(|_| AppError::not_found("头像不存在").into_api(request_id))?;
    Ok(([(header::CONTENT_TYPE, "image/jpeg")], bytes).into_response())
}

/// `PUT /api/v1/me/avatar`（受保护）：选用内置头像。
#[derive(Debug, Deserialize)]
pub struct SetPresetRequest {
    pub preset: String,
}

#[derive(Debug, Serialize)]
pub struct AvatarData {
    pub avatar_url: Option<String>,
}

pub async fn set_preset(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<SetPresetRequest>,
) -> Result<Json<ApiResponse<AvatarData>>, ApiError> {
    if !PRESET_KEYS.contains(&payload.preset.as_str()) {
        return Err(AppError::validation("头像标识不合法").into_api(request_id));
    }
    let url = preset_url(&payload.preset);
    state
        .auth
        .set_avatar(context.user.user_id, Some(&url))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        AvatarData {
            avatar_url: Some(url),
        },
        &request_id,
        "头像已更新",
    )))
}

/// `POST /api/v1/me/avatar`（受保护）：上传裁剪后的头像（multipart 字段 `file`）。
pub async fn upload(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Json<ApiResponse<AvatarData>>, ApiError> {
    let mut multipart = multipart.map_err(|_| {
        AppError::validation("请以 multipart 表单上传头像文件").into_api(request_id.clone())
    })?;
    let mut file_bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::validation("头像文件读取失败").into_api(request_id.clone()))?
    {
        if field.name() == Some("file") {
            let bytes = field.bytes().await.map_err(|_| {
                AppError::validation("头像文件读取失败").into_api(request_id.clone())
            })?;
            file_bytes = Some(bytes.to_vec());
            break;
        }
    }
    let bytes = file_bytes.ok_or_else(|| {
        AppError::validation("缺少头像文件字段 file").into_api(request_id.clone())
    })?;
    if bytes.is_empty() {
        return Err(AppError::validation("头像文件为空").into_api(request_id));
    }
    if bytes.len() > MAX_AVATAR_BYTES {
        return Err(AppError::validation("头像文件超过 2MB 上限").into_api(request_id));
    }

    let file = format!("avatars/{}.jpg", context.user.user_id);
    state
        .storage
        .put(&file, &bytes)
        .await
        .map_err(|_| AppError::internal("头像存储失败").into_api(request_id.clone()))?;

    // 查询参数版本戳：浏览器/CDN 缓存失效（同一文件名内容会变）
    let version = chrono::Utc::now().timestamp_millis();
    let url = format!(
        "/api/v1/avatars/uploads/{}.jpg?v={}",
        context.user.user_id, version
    );
    state
        .auth
        .set_avatar(context.user.user_id, Some(&url))
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        AvatarData {
            avatar_url: Some(url),
        },
        &request_id,
        "头像已更新",
    )))
}

/// `DELETE /api/v1/me/avatar`（受保护）：恢复默认（清空 avatar_url，删除上传文件）。
pub async fn remove(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<AvatarData>>, ApiError> {
    let _ = state
        .storage
        .delete(&format!("avatars/{}.jpg", context.user.user_id))
        .await;
    state
        .auth
        .set_avatar(context.user.user_id, None)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok(
        AvatarData { avatar_url: None },
        &request_id,
        "已恢复默认头像",
    )))
}

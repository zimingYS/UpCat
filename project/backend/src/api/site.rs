//! 站点管理配置 API：壁纸库与分配 / 三端菜单 / 页面开关。
//!
//! - `GET    /site/config`：任意登录用户可读（登录页未登录时取壁纸）；
//! - `PUT    /admin/site/config`：仅管理员，整份保存（wallpapers / menus / pages / wallpaperHidden）；
//! - `POST   /admin/site/wallpapers`：仅管理员，上传壁纸（multipart `file`）；
//! - `DELETE /admin/site/wallpapers/{id}`：仅管理员，删除壁纸（上传的删文件，内置的记入隐藏名单）；
//! - `GET    /site/wallpapers/{file}`：公开读取壁纸图片（`<img>` 无法带 Bearer）。

use axum::{
    Extension, Json,
    extract::multipart::MultipartRejection,
    extract::{Multipart, Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::auth_middleware::AuthContext;
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

use super::ops::require_admin;

#[derive(Debug, Serialize)]
pub struct SiteConfigDto {
    /// 壁纸分配：`{ defaultLogin: "wall-tree", defaultMain: "wall-meadow" }`
    /// （旧版 `default` / `login` / `main` 仍兼容读取），空串表示未指定（回退内置默认）
    pub wallpapers: Value,
    /// 上传壁纸库：`[{ id, name, url }]`；内置壁纸由前端注册表提供
    #[serde(rename = "wallpaperLib")]
    pub wallpaper_lib: Value,
    /// 已删除的内置壁纸 id（内置壁纸编译进包，只能隐藏不能物理删除）
    #[serde(rename = "wallpaperHidden")]
    pub wallpaper_hidden: Value,
    /// 三端菜单覆盖：`{ admin: [...], teacher: [...], student: [...] }`；缺省端用前端默认注册表
    pub menus: Value,
    /// 页面开关：`{ disabled: ["/assessment", ...] }`
    pub pages: Value,
}

#[derive(Debug, Deserialize)]
pub struct SiteConfigPut {
    #[serde(default)]
    pub wallpapers: Option<Value>,
    #[serde(default)]
    #[serde(rename = "wallpaperHidden", alias = "wallpaper_hidden")]
    pub wallpaper_hidden: Option<Value>,
    #[serde(default)]
    pub menus: Option<Value>,
    #[serde(default)]
    pub pages: Option<Value>,
}

fn empty_object() -> Value {
    Value::Object(serde_json::Map::new())
}

fn pool_or_unavailable(state: &AppState, request_id: &RequestId) -> Result<sqlx::PgPool, ApiError> {
    state
        .db
        .clone()
        .ok_or_else(|| AppError::service_unavailable("数据库不可用").into_api(request_id.clone()))
}

/// `GET /site/config`（公开：登录页未登录即需读取壁纸分配）
pub async fn get_config(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Result<Json<ApiResponse<SiteConfigDto>>, ApiError> {
    let pool = pool_or_unavailable(&state, &request_id)?;
    let all = crate::infrastructure::site_repo::get_all(&pool)
        .await
        .map_err(|e| {
            AppError::internal(format!("读取站点配置失败: {e}")).into_api(request_id.clone())
        })?;
    let dto = SiteConfigDto {
        wallpapers: all.get("wallpapers").cloned().unwrap_or_else(empty_object),
        wallpaper_lib: all
            .get(WALLPAPER_LIB_KEY)
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new())),
        wallpaper_hidden: all
            .get(WALLPAPER_HIDDEN_KEY)
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new())),
        menus: all.get("menus").cloned().unwrap_or_else(empty_object),
        pages: all.get("pages").cloned().unwrap_or_else(empty_object),
    };
    Ok(Json(ApiResponse::ok(dto, &request_id, "请求成功")))
}

/// `PUT /admin/site/config`
pub async fn put_config(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<SiteConfigPut>,
) -> Result<Json<ApiResponse<serde_json::Value>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;
    let pool = pool_or_unavailable(&state, &request_id)?;
    let admin_id = context.user.user_id;

    // 基本校验：wallpapers / menus / pages 必须是对象，wallpaperHidden 必须是字符串数组，
    // 防止把整份配置写坏
    for (key, value) in [
        ("wallpapers", &payload.wallpapers),
        ("menus", &payload.menus),
        ("pages", &payload.pages),
    ] {
        if let Some(v) = value
            && !v.is_object()
        {
            return Err(AppError::bad_request(format!("站点配置 {key} 必须是对象"))
                .into_api(request_id.clone()));
        }
    }
    if let Some(v) = &payload.wallpaper_hidden {
        let ok = v
            .as_array()
            .map(|arr| arr.iter().all(Value::is_string))
            .unwrap_or(false);
        if !ok {
            return Err(
                AppError::bad_request("站点配置 wallpaperHidden 必须是字符串数组")
                    .into_api(request_id.clone()),
            );
        }
    }

    let mut saved = Vec::<&str>::new();
    if let Some(v) = &payload.wallpapers {
        crate::infrastructure::site_repo::put(&pool, "wallpapers", v, Some(admin_id))
            .await
            .map_err(|e| {
                AppError::internal(format!("保存壁纸配置失败: {e}")).into_api(request_id.clone())
            })?;
        saved.push("wallpapers");
    }
    if let Some(v) = &payload.menus {
        crate::infrastructure::site_repo::put(&pool, "menus", v, Some(admin_id))
            .await
            .map_err(|e| {
                AppError::internal(format!("保存菜单配置失败: {e}")).into_api(request_id.clone())
            })?;
        saved.push("menus");
    }
    if let Some(v) = &payload.pages {
        crate::infrastructure::site_repo::put(&pool, "pages", v, Some(admin_id))
            .await
            .map_err(|e| {
                AppError::internal(format!("保存页面开关失败: {e}")).into_api(request_id.clone())
            })?;
        saved.push("pages");
    }
    if let Some(v) = &payload.wallpaper_hidden {
        crate::infrastructure::site_repo::put(&pool, WALLPAPER_HIDDEN_KEY, v, Some(admin_id))
            .await
            .map_err(|e| {
                AppError::internal(format!("保存壁纸隐藏名单失败: {e}"))
                    .into_api(request_id.clone())
            })?;
        saved.push("wallpaperHidden");
    }
    Ok(Json(ApiResponse::ok(
        serde_json::json!({ "saved": saved }),
        &request_id,
        "保存成功",
    )))
}

/* ============================ 壁纸库 ============================ */

/// 站点配置里存放上传壁纸清单的键
const WALLPAPER_LIB_KEY: &str = "wallpaper_lib";
/// 站点配置里存放「已删除的内置壁纸」的键（内置图编译进包，只能隐藏）
const WALLPAPER_HIDDEN_KEY: &str = "wallpaper_hidden";
/// 单张壁纸大小上限。前端已按 2560px 压缩，8MB 足够覆盖原图直传
const MAX_WALLPAPER_BYTES: usize = 8 * 1024 * 1024;
/// 壁纸库条目上限：避免 JSONB 无限膨胀
const MAX_WALLPAPER_ITEMS: usize = 60;

/// 壁纸库条目（前端直接当 `<img src>` 用）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperItem {
    /// `up-<uuid>`：与内置 `wall-*` 区分
    pub id: String,
    /// 展示名（上传文件名去扩展名）
    pub name: String,
    /// 公开读取地址
    pub url: String,
}

/// 按魔数识别图片类型：只接受位图，杜绝把任意文件当图床
fn sniff_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() > 3 && bytes[0..3] == [0xFF, 0xD8, 0xFF] {
        Some("jpg")
    } else if bytes.len() > 8 && bytes[0..8] == *b"\x89PNG\r\n\x1a\n" {
        Some("png")
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn ext_mime(ext: &str) -> Option<&'static str> {
    match ext {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// 上传文件名 → 展示名：去扩展名、截断、去控制字符
fn display_name(file_name: &str, ext: &str) -> String {
    let stem = file_name
        .rsplit('/')
        .next()
        .unwrap_or(file_name)
        .trim_end_matches(&format!(".{ext}"))
        .trim_end_matches(".jpeg");
    let cleaned: String = stem.chars().filter(|c| !c.is_control()).take(28).collect();
    if cleaned.trim().is_empty() {
        "自定义壁纸".to_string()
    } else {
        cleaned.trim().to_string()
    }
}

async fn read_lib(pool: &sqlx::PgPool) -> Result<Vec<WallpaperItem>, String> {
    match crate::infrastructure::site_repo::get(pool, WALLPAPER_LIB_KEY).await? {
        Some(v) => serde_json::from_value(v).map_err(|e| format!("壁纸库解析失败: {e}")),
        None => Ok(Vec::new()),
    }
}

async fn read_hidden(pool: &sqlx::PgPool) -> Result<Vec<String>, String> {
    match crate::infrastructure::site_repo::get(pool, WALLPAPER_HIDDEN_KEY).await? {
        Some(v) => serde_json::from_value(v).map_err(|e| format!("壁纸隐藏名单解析失败: {e}")),
        None => Ok(Vec::new()),
    }
}

/// `POST /admin/site/wallpapers`（管理员）：上传壁纸并追加到壁纸库。
pub async fn upload_wallpaper(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Json<ApiResponse<serde_json::Value>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;
    let pool = pool_or_unavailable(&state, &request_id)?;

    let mut multipart = multipart.map_err(|_| {
        AppError::validation("请以 multipart 表单上传壁纸").into_api(request_id.clone())
    })?;
    let mut file_name = String::new();
    let mut file_bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::validation("壁纸文件读取失败").into_api(request_id.clone()))?
    {
        if field.name() == Some("file") {
            file_name = field.file_name().unwrap_or("").to_string();
            let bytes = field.bytes().await.map_err(|_| {
                AppError::validation("壁纸文件读取失败").into_api(request_id.clone())
            })?;
            file_bytes = Some(bytes.to_vec());
        }
    }
    let bytes = file_bytes.ok_or_else(|| {
        AppError::validation("缺少壁纸文件字段 file").into_api(request_id.clone())
    })?;
    if bytes.is_empty() {
        return Err(AppError::validation("壁纸文件为空").into_api(request_id));
    }
    if bytes.len() > MAX_WALLPAPER_BYTES {
        return Err(AppError::validation("壁纸文件超过 8MB 上限").into_api(request_id));
    }
    let ext = sniff_image(&bytes).ok_or_else(|| {
        AppError::validation("仅支持 JPG / PNG / WebP 格式的图片").into_api(request_id.clone())
    })?;

    let mut lib = read_lib(&pool)
        .await
        .map_err(|e| AppError::internal(e).into_api(request_id.clone()))?;
    if lib.len() >= MAX_WALLPAPER_ITEMS {
        return Err(AppError::validation(format!(
            "壁纸库最多 {MAX_WALLPAPER_ITEMS} 张，请先删除不再使用的壁纸"
        ))
        .into_api(request_id));
    }

    let uuid = uuid::Uuid::new_v4();
    let key = format!("wallpapers/{uuid}.{ext}");
    state
        .storage
        .put(&key, &bytes)
        .await
        .map_err(|_| AppError::internal("壁纸存储失败").into_api(request_id.clone()))?;

    let item = WallpaperItem {
        id: format!("up-{uuid}"),
        name: display_name(&file_name, ext),
        url: format!("/api/v1/site/wallpapers/{uuid}.{ext}"),
    };
    lib.push(item.clone());
    let value = serde_json::to_value(&lib).map_err(|e| {
        AppError::internal(format!("壁纸库序列化失败: {e}")).into_api(request_id.clone())
    })?;
    crate::infrastructure::site_repo::put(
        &pool,
        WALLPAPER_LIB_KEY,
        &value,
        Some(context.user.user_id),
    )
    .await
    .map_err(|e| AppError::internal(format!("保存壁纸库失败: {e}")).into_api(request_id.clone()))?;

    Ok(Json(ApiResponse::ok(
        serde_json::json!({ "item": item, "library": lib }),
        &request_id,
        "壁纸已上传",
    )))
}

/// `DELETE /admin/site/wallpapers/{id}`（管理员）：删除壁纸并清空引用。
///
/// - 上传壁纸（`up-*`）：删文件 + 移出壁纸库；
/// - 内置壁纸（`wall-*`）：编译期打包，无法物理删除，记入隐藏名单后不再出现在壁纸库与用户切换面板，
///   可通过 `PUT /admin/site/config` 传 `wallpaperHidden: []` 恢复。
///
/// 三端分配里正好引用这张图时一并置空（回退默认壁纸），避免悬空 id 让页面变成纯色底。
pub async fn delete_wallpaper(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<serde_json::Value>>, ApiError> {
    require_admin(&context).map_err(|e| e.into_api(request_id.clone()))?;
    let pool = pool_or_unavailable(&state, &request_id)?;

    let mut lib = read_lib(&pool)
        .await
        .map_err(|e| AppError::internal(e).into_api(request_id.clone()))?;
    let mut hidden = read_hidden(&pool)
        .await
        .map_err(|e| AppError::internal(e).into_api(request_id.clone()))?;

    if id.starts_with("up-") {
        let at = lib
            .iter()
            .position(|w| w.id == id)
            .ok_or_else(|| AppError::not_found("壁纸不存在").into_api(request_id.clone()))?;
        let item = lib.remove(at);

        // 文件按 uuid 命名：从 url 取末段即可（已由服务端生成，不含外部输入）
        if let Some(file) = item.url.rsplit('/').next() {
            let _ = state.storage.delete(&format!("wallpapers/{file}")).await;
        }
        let value = serde_json::to_value(&lib).map_err(|e| {
            AppError::internal(format!("壁纸库序列化失败: {e}")).into_api(request_id.clone())
        })?;
        crate::infrastructure::site_repo::put(
            &pool,
            WALLPAPER_LIB_KEY,
            &value,
            Some(context.user.user_id),
        )
        .await
        .map_err(|e| {
            AppError::internal(format!("保存壁纸库失败: {e}")).into_api(request_id.clone())
        })?;
    } else {
        // 内置壁纸：id 形如 wall-tree，仅允许字母数字与连字符，防止写入畸形配置
        let valid = !id.is_empty()
            && id.len() <= 40
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(AppError::not_found("壁纸不存在").into_api(request_id));
        }
        if !hidden.iter().any(|h| h == &id) {
            hidden.push(id.clone());
        }
        let value = serde_json::to_value(&hidden).map_err(|e| {
            AppError::internal(format!("壁纸隐藏名单序列化失败: {e}")).into_api(request_id.clone())
        })?;
        crate::infrastructure::site_repo::put(
            &pool,
            WALLPAPER_HIDDEN_KEY,
            &value,
            Some(context.user.user_id),
        )
        .await
        .map_err(|e| {
            AppError::internal(format!("保存壁纸隐藏名单失败: {e}")).into_api(request_id.clone())
        })?;
    }

    // 清理引用：只动空引用，其他分配保持不变
    let mut wallpapers = crate::infrastructure::site_repo::get(&pool, "wallpapers")
        .await
        .map_err(|e| AppError::internal(e).into_api(request_id.clone()))?
        .filter(Value::is_object)
        .unwrap_or_else(empty_object);
    let mut touched = false;
    if let Some(map) = wallpapers.as_object_mut() {
        for key in ["defaultLogin", "defaultMain", "login", "main", "default"] {
            if map.get(key).and_then(Value::as_str) == Some(id.as_str()) {
                map.insert(key.to_string(), Value::String(String::new()));
                touched = true;
            }
        }
        if touched {
            crate::infrastructure::site_repo::put(
                &pool,
                "wallpapers",
                &wallpapers,
                Some(context.user.user_id),
            )
            .await
            .map_err(|e| {
                AppError::internal(format!("清理壁纸引用失败: {e}")).into_api(request_id.clone())
            })?;
        }
    }

    Ok(Json(ApiResponse::ok(
        serde_json::json!({ "library": lib, "wallpapers": wallpapers, "hidden": hidden }),
        &request_id,
        "壁纸已删除",
    )))
}

/// `GET /site/wallpapers/{file}`（公开）：读取上传壁纸。
pub async fn wallpaper_file(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(file): Path<String>,
) -> Result<Response, ApiError> {
    // 仅允许 `<uuid>.<ext>` 形态，杜绝路径拼接注入
    let (stem, ext) = file
        .rsplit_once('.')
        .ok_or_else(|| AppError::not_found("壁纸不存在").into_api(request_id.clone()))?;
    let mime = ext_mime(&ext.to_ascii_lowercase())
        .ok_or_else(|| AppError::not_found("壁纸不存在").into_api(request_id.clone()))?;
    if uuid::Uuid::parse_str(stem).is_err() {
        return Err(AppError::not_found("壁纸不存在").into_api(request_id));
    }
    let bytes = state
        .storage
        .read(&format!("wallpapers/{file}"))
        .await
        .map_err(|_| AppError::not_found("壁纸不存在").into_api(request_id))?;
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            // uuid 文件名内容不变，可长期缓存
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        bytes,
    )
        .into_response())
}

//! 认证与个人信息 API：`/auth/captcha`、`/auth/login`、`/auth/register`、`/auth/logout`、`/me`。

use axum::Json;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::{AccessToken, AuthContext};
use crate::domain::ports::PortError;
use crate::error::{ApiError, ApiResponse, AppError, ErrorCode, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    /// 图形验证码标识（`CAPTCHA_ENABLED=true` 时必填）。
    #[serde(default)]
    pub code_key: Option<String>,
    /// 用户输入的验证码（大小写不敏感，`CAPTCHA_ENABLED=true` 时必填）。
    #[serde(default)]
    pub security_code: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserSummary {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub roles: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct LoginData {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_at: DateTime<Utc>,
    pub user: UserSummary,
}

/// 图形验证码响应数据（字段顺序对齐后端契约：`code_key`、`captcha_picture`）。
#[derive(Debug, Serialize)]
pub struct CaptchaData {
    pub code_key: String,
    pub captcha_picture: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    /// 真实姓名（可选，设置后作为昵称显示）。
    #[serde(default)]
    pub display_name: Option<String>,
    /// 图形验证码标识（`CAPTCHA_ENABLED=true` 时必填）。
    #[serde(default)]
    pub code_key: Option<String>,
    /// 用户输入的验证码（大小写不敏感，`CAPTCHA_ENABLED=true` 时必填）。
    #[serde(default)]
    pub security_code: Option<String>,
}

/// 注册响应数据。
#[derive(Debug, Serialize)]
pub struct RegisterData {
    pub id: Uuid,
    pub username: String,
}

#[derive(Debug, Serialize)]
pub struct LogoutData {
    pub revoked: bool,
}

#[derive(Debug, Serialize)]
pub struct MeData {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    /// 头像相对路径（内置头像库或上传头像），NULL = 未设置。
    pub avatar_url: Option<String>,
    pub student_no: Option<String>,
    pub college: Option<String>,
    pub major: Option<String>,
    pub grade: Option<String>,
    /// 班级（学籍档案抽屉）。
    pub class_name: Option<String>,
    /// GPA（4 分制，文本承载 numeric）。
    pub gpa: Option<String>,
    /// 目标方向：employ / kaoyan / baoyan / abroad / undecided。
    pub goal_direction: Option<String>,
    /// 已选技能标签 slug 列表。
    pub skill_tags: Vec<String>,
    /// 指导老师显示名（管理端分配，学生只读）；未分配 null。
    pub advisor_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<String>,
    pub age: Option<i16>,
    pub bio: Option<String>,
    /// 账号创建时间（RFC3339），个人中心展示注册时间。
    pub created_at: Option<String>,
    pub roles: Vec<&'static str>,
}

/// `PATCH /me` 请求体：字段缺省 = 不修改；空串 = 清空该字段。
/// 学籍档案字段（student_no 等）仅学生语义，写入 student_profiles。
#[derive(Debug, Deserialize, Default)]
pub struct ProfilePatchRequest {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub gender: Option<String>,
    #[serde(default)]
    pub age: Option<i16>,
    #[serde(default)]
    pub bio: Option<String>,
    #[serde(default)]
    pub student_no: Option<String>,
    #[serde(default)]
    pub grade: Option<String>,
    #[serde(default)]
    pub class_name: Option<String>,
    #[serde(default)]
    pub major: Option<String>,
    #[serde(default)]
    pub gpa: Option<String>,
    #[serde(default)]
    pub goal_direction: Option<String>,
    /// Some(vec) = 整体替换技能标签（空 vec 清空）。
    #[serde(default)]
    pub skill_tags: Option<Vec<String>>,
}

/// `POST /me/password` 请求体。
#[derive(Debug, Deserialize)]
pub struct PasswordChangeRequest {
    pub old_password: String,
    pub new_password: String,
}

/// `POST /api/v1/auth/login`（公开）。
pub async fn login(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginData>>, ApiError> {
    let username = payload.username.trim().to_string();
    if username.is_empty() || payload.password.is_empty() {
        return Err(AppError::validation("用户名和密码不能为空").into_api(request_id));
    }
    if username.len() > 150 || payload.password.len() > 1024 {
        return Err(AppError::validation("用户名或密码长度不合法").into_api(request_id));
    }

    // D-04：连续失败锁定（按用户名），锁定期内拒绝一切尝试。
    if let Err(remain) = state.login_guard.check_login(&username) {
        return Err(AppError::coded(
            ErrorCode::RateLimited,
            format!("尝试过于频繁，账号已临时锁定，请 {remain} 秒后再试"),
        )
        .into_api(request_id));
    }

    let result = match state
        .auth
        .login(
            &username,
            &payload.password,
            payload.code_key.as_deref(),
            payload.security_code.as_deref(),
        )
        .await
    {
        Ok(result) => {
            state.login_guard.record_login_success(&username);
            result
        }
        Err(err) => {
            // 仅凭证错误计入失败次数；验证码/限流等其他错误不牵连账号锁定。
            if err.error_code() == ErrorCode::AuthInvalidCredentials {
                state.login_guard.record_login_failure(&username);
            }
            return Err(err.into_api(request_id));
        }
    };

    let avatar_url = state
        .auth
        .profile_extras_of(result.user.user_id)
        .await
        .ok()
        .and_then(|extras| extras.avatar_url);

    let user = UserSummary {
        id: result.user.user_id,
        username: result.user.username.clone(),
        display_name: result
            .profile
            .as_ref()
            .and_then(|profile| profile.display_name.clone()),
        avatar_url,
        roles: result.user.role_names(),
    };

    Ok(Json(ApiResponse::ok(
        LoginData {
            access_token: result.access_token,
            token_type: "Bearer",
            expires_at: result.expires_at,
            user,
        },
        &request_id,
        "登录成功",
    )))
}

/// `POST /api/v1/auth/register`（公开）：注册新账号，成功返回 201。
pub async fn register(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<ApiResponse<RegisterData>>), ApiError> {
    let username = payload.username.trim().to_string();
    if username.is_empty() || payload.password.is_empty() {
        return Err(AppError::validation("用户名和密码不能为空").into_api(request_id));
    }

    let result = match state
        .auth
        .register(
            &username,
            &payload.password,
            payload.display_name.as_deref(),
            payload.code_key.as_deref(),
            payload.security_code.as_deref(),
        )
        .await
    {
        Ok(result) => result,
        Err(err) => return Err(err.into_api(request_id)),
    };

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::created(
            RegisterData {
                id: result.id,
                username: result.username,
            },
            &request_id,
            "注册成功",
        )),
    ))
}

/// `GET /api/v1/auth/captcha`（公开）：发放一张图形验证码。
pub async fn captcha(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    headers: axum::http::HeaderMap,
) -> Result<Json<ApiResponse<CaptchaData>>, ApiError> {
    // D-04：按 IP 限频，防脚本批量刷验证码。
    let ip = crate::infrastructure::rate_limit::client_ip(&headers);
    if let Err(remain) = state.login_guard.check_captcha(&ip) {
        return Err(AppError::coded(
            ErrorCode::RateLimited,
            format!("验证码请求过于频繁，请 {remain} 秒后再试"),
        )
        .into_api(request_id));
    }
    match state.captcha.issue().await {
        Ok(captcha) => Ok(Json(ApiResponse::ok(
            CaptchaData {
                code_key: captcha.code_key,
                captcha_picture: captcha.captcha_picture,
            },
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(map_captcha_error(err).into_api(request_id)),
    }
}

/// 验证码签发失败一律映射为内部错误，不向客户端泄露底层细节。
fn map_captcha_error(err: PortError) -> AppError {
    match err {
        PortError::Failure(detail) => {
            tracing::error!(error = %detail, "captcha issue failed");
            AppError::internal("验证码生成失败")
        }
        PortError::InvalidHash => AppError::internal("验证码生成失败"),
    }
}

/// `POST /api/v1/auth/logout`（受保护）：撤销当前会话，幂等。
pub async fn logout(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Extension(access): Extension<AccessToken>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<LogoutData>>, ApiError> {
    match state.auth.logout(&access.0).await {
        Ok(()) => Ok(Json(ApiResponse::ok(
            LogoutData { revoked: true },
            &request_id,
            "已退出登录",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/me`（受保护）：返回当前用户资料与角色。
pub async fn me(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
) -> Result<Json<ApiResponse<MeData>>, ApiError> {
    let user = context.user;
    let profile = context.profile;
    let extras = state
        .auth
        .profile_extras_of(user.user_id)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    let data = MeData {
        id: user.user_id,
        username: user.username.clone(),
        display_name: profile
            .as_ref()
            .and_then(|profile| profile.display_name.clone())
            .or_else(|| Some(user.username.clone())),
        avatar_url: extras.avatar_url.clone(),
        student_no: profile
            .as_ref()
            .and_then(|profile| profile.student_no.clone()),
        college: profile.as_ref().and_then(|profile| profile.college.clone()),
        major: profile.as_ref().and_then(|profile| profile.major.clone()),
        grade: profile.as_ref().and_then(|profile| profile.grade.clone()),
        class_name: profile
            .as_ref()
            .and_then(|profile| profile.class_name.clone()),
        gpa: profile.as_ref().and_then(|profile| profile.gpa.clone()),
        goal_direction: profile
            .as_ref()
            .and_then(|profile| profile.goal_direction.clone()),
        skill_tags: profile
            .as_ref()
            .map(|profile| profile.skill_tags.clone())
            .unwrap_or_default(),
        advisor_name: profile
            .as_ref()
            .and_then(|profile| profile.advisor_name.clone()),
        email: extras.email,
        phone: extras.phone,
        gender: extras.gender,
        age: extras.age,
        bio: extras.bio,
        created_at: extras.created_at.map(|t| t.to_rfc3339()),
        roles: user.role_names(),
    };

    Ok(Json(ApiResponse::ok(data, &request_id, "请求成功")))
}

/// `PATCH /api/v1/me`（受保护）：更新个人资料与学籍档案，返回更新后的字段快照。
pub async fn me_patch(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<ProfilePatchRequest>,
) -> Result<Json<ApiResponse<ProfilePatchDto>>, ApiError> {
    let patch = crate::domain::ports::ProfilePatch {
        display_name: payload.display_name.clone(),
        email: payload.email,
        phone: payload.phone,
        gender: payload.gender,
        age: payload.age,
        bio: payload.bio,
    };
    let extras = state
        .auth
        .update_profile(context.user.user_id, patch)
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;

    // 学籍档案字段任一出现即走 student_profiles 写入（抽屉「保存档案」）。
    let file_requested = payload.student_no.is_some()
        || payload.grade.is_some()
        || payload.class_name.is_some()
        || payload.major.is_some()
        || payload.gpa.is_some()
        || payload.goal_direction.is_some()
        || payload.skill_tags.is_some();
    let file = if file_requested {
        Some(
            state
                .auth
                .update_student_file(
                    context.user.user_id,
                    crate::domain::ports::StudentFilePatch {
                        student_no: payload.student_no,
                        grade: payload.grade,
                        class_name: payload.class_name,
                        major: payload.major,
                        gpa: payload.gpa,
                        goal_direction: payload.goal_direction,
                        skill_tags: payload.skill_tags,
                    },
                )
                .await
                .map_err(|err| err.into_api(request_id.clone()))?,
        )
    } else {
        None
    };

    Ok(Json(ApiResponse::ok(
        ProfilePatchDto {
            email: extras.email,
            phone: extras.phone,
            gender: extras.gender,
            age: extras.age,
            bio: extras.bio,
            student_no: file.as_ref().and_then(|p| p.student_no.clone()),
            grade: file.as_ref().and_then(|p| p.grade.clone()),
            class_name: file.as_ref().and_then(|p| p.class_name.clone()),
            major: file.as_ref().and_then(|p| p.major.clone()),
            gpa: file.as_ref().and_then(|p| p.gpa.clone()),
            goal_direction: file.as_ref().and_then(|p| p.goal_direction.clone()),
            skill_tags: file.map(|p| p.skill_tags).unwrap_or_default(),
        },
        &request_id,
        "资料已更新",
    )))
}

/// 更新后的资料快照。
#[derive(Debug, Serialize)]
pub struct ProfilePatchDto {
    pub email: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<String>,
    pub age: Option<i16>,
    pub bio: Option<String>,
    pub student_no: Option<String>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub major: Option<String>,
    pub gpa: Option<String>,
    pub goal_direction: Option<String>,
    pub skill_tags: Vec<String>,
}

/// `POST /api/v1/me/password`（受保护）：修改密码。
pub async fn me_password(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    context: AuthContext,
    Json(payload): Json<PasswordChangeRequest>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    let old = payload.old_password;
    let new = payload.new_password;
    state
        .auth
        .change_password(context.user.user_id, old.trim(), new.trim())
        .await
        .map_err(|err| err.into_api(request_id.clone()))?;
    Ok(Json(ApiResponse::ok((), &request_id, "密码已更新")))
}

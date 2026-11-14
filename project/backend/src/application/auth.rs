//! 认证用例：登录、登出、取当前用户、授权判定。

use std::sync::{Arc, OnceLock};

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use uuid::Uuid;

use crate::domain::auth::{NewAccount, NewSession};
use crate::domain::ports::{
    AccountRepo, CaptchaIssuer, IdentityRepo, PasswordHasher, PortError, ProfileExtras,
    ProfilePatch, RepoError, SessionRepo, StudentFilePatch, TokenService,
};
use crate::domain::user::{CurrentUser, Profile};
use crate::error::{AppError, ErrorCode};

/// 登录结果。
pub struct LoginResult {
    pub access_token: String,
    pub expires_at: DateTime<Utc>,
    pub user: CurrentUser,
    pub profile: Option<Profile>,
}

/// 注册结果。
pub struct RegisterResult {
    pub id: Uuid,
    pub username: String,
}

/// 认证服务（用例编排）。
pub struct AuthService {
    token_ttl_seconds: u64,
    hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn TokenService>,
    accounts: Arc<dyn AccountRepo>,
    sessions: Arc<dyn SessionRepo>,
    identities: Arc<dyn IdentityRepo>,
    /// 图形验证码端口（签发与一次性校验）。
    captcha: Arc<dyn CaptchaIssuer>,
    /// 验证码开关；关闭时登录忽略验证码字段（演示/联调）。
    captcha_enabled: bool,
    /// 账号不存在时用于等时校验的哑哈希（惰性生成一次）。
    dummy_hash: OnceLock<String>,
}

impl AuthService {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        token_ttl_seconds: u64,
        hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn TokenService>,
        accounts: Arc<dyn AccountRepo>,
        sessions: Arc<dyn SessionRepo>,
        identities: Arc<dyn IdentityRepo>,
        captcha: Arc<dyn CaptchaIssuer>,
        captcha_enabled: bool,
    ) -> Self {
        Self {
            token_ttl_seconds,
            hasher,
            tokens,
            accounts,
            sessions,
            identities,
            captcha,
            captcha_enabled,
            dummy_hash: OnceLock::new(),
        }
    }

    /// 更新个人资料（PATCH /me）：只更新显式传入的字段，长度与取值在此校验。
    pub async fn update_profile(
        &self,
        user_id: Uuid,
        patch: ProfilePatch,
    ) -> Result<ProfileExtras, AppError> {
        if let Some(name) = patch.display_name.as_deref()
            && name.chars().count() > 60
        {
            return Err(AppError::validation("显示名称不能超过 60 字"));
        }
        if let Some(email) = patch.email.as_deref()
            && !email.is_empty()
            && (email.len() > 120 || !email.contains('@'))
        {
            return Err(AppError::validation("邮箱格式不合法"));
        }
        if let Some(phone) = patch.phone.as_deref()
            && !phone.is_empty()
            && (phone.len() > 20 || !phone.chars().all(|c| c.is_ascii_digit() || c == '+'))
        {
            return Err(AppError::validation("手机号格式不合法"));
        }
        if let Some(gender) = patch.gender.as_deref()
            && !matches!(gender, "" | "male" | "female" | "secret")
        {
            return Err(AppError::validation("性别取值不合法"));
        }
        if let Some(age) = patch.age
            && !(10..=80).contains(&age)
        {
            return Err(AppError::validation("年龄取值不合法"));
        }
        if let Some(bio) = patch.bio.as_deref()
            && bio.chars().count() > 500
        {
            return Err(AppError::validation("个人简介不能超过 500 字"));
        }
        self.accounts
            .update_profile(user_id, &patch)
            .await
            .map_err(map_repo_error)?;
        self.accounts
            .profile_extras(user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 读取个人资料扩展列（GET /me 用）。
    pub async fn profile_extras_of(&self, user_id: Uuid) -> Result<ProfileExtras, AppError> {
        self.accounts
            .profile_extras(user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 设置头像 URL（内置头像库或上传头像的相对路径；None = 恢复默认）。
    pub async fn set_avatar(&self, user_id: Uuid, url: Option<&str>) -> Result<(), AppError> {
        self.accounts
            .update_avatar(user_id, url)
            .await
            .map_err(map_repo_error)
    }

    /// 更新学籍档案（PATCH /me 携带学籍字段时）：校验后写入 student_profiles，
    /// 返回更新后的完整学生资料。
    pub async fn update_student_file(
        &self,
        user_id: Uuid,
        patch: StudentFilePatch,
    ) -> Result<Profile, AppError> {
        if let Some(no) = patch.student_no.as_deref() {
            if no.is_empty() {
                return Err(AppError::validation("学号不能为空"));
            }
            if no.chars().count() > 32 {
                return Err(AppError::validation("学号长度不能超过 32 字"));
            }
        }
        if let Some(g) = patch.grade.as_deref()
            && !g.is_empty()
            && (g.chars().count() > 16)
        {
            return Err(AppError::validation("年级格式不合法"));
        }
        if let Some(c) = patch.class_name.as_deref()
            && c.chars().count() > 32
        {
            return Err(AppError::validation("班级长度不能超过 32 字"));
        }
        if let Some(m) = patch.major.as_deref() {
            if m.is_empty() {
                return Err(AppError::validation("专业不能为空"));
            }
            if m.chars().count() > 60 {
                return Err(AppError::validation("专业长度不能超过 60 字"));
            }
        }
        if let Some(gpa) = patch.gpa.as_deref()
            && !gpa.is_empty()
        {
            let value: f32 = gpa
                .parse()
                .map_err(|_| AppError::validation("GPA 格式不合法，需为 0-5 之间的数字"))?;
            if !(0.0..=5.0).contains(&value) {
                return Err(AppError::validation("GPA 取值范围为 0-5（4 分制）"));
            }
        }
        if let Some(d) = patch.goal_direction.as_deref()
            && !matches!(
                d,
                "" | "employ" | "kaoyan" | "baoyan" | "abroad" | "undecided"
            )
        {
            return Err(AppError::validation("目标方向取值不合法"));
        }
        if let Some(tags) = &patch.skill_tags {
            if tags.len() > 30 {
                return Err(AppError::validation("技能标签最多选择 30 项"));
            }
            for slug in tags {
                let slug = slug.trim();
                if slug.is_empty()
                    || slug.len() > 40
                    || !slug.chars().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_'
                    })
                {
                    return Err(AppError::validation("技能标签标识不合法"));
                }
            }
        }
        self.accounts
            .update_student_file(user_id, &patch)
            .await
            .map_err(map_repo_error)?;
        self.identities
            .load_profile(user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("学生档案不存在"))
    }

    /// 修改密码：校验旧密码后写入新哈希。
    pub async fn change_password(
        &self,
        user_id: Uuid,
        old_password: &str,
        new_password: &str,
    ) -> Result<(), AppError> {
        let account = self
            .accounts
            .find_by_id(user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("账号不存在"))?;
        let ok = self
            .hasher
            .verify(old_password, &account.password_hash)
            .map_err(map_port_error)?;
        if !ok {
            return Err(AppError::validation("原密码不正确"));
        }
        if new_password.chars().count() < 8 || new_password.chars().count() > 64 {
            return Err(AppError::validation("新密码长度需为 8-64 位"));
        }
        if new_password == old_password {
            return Err(AppError::validation("新密码不能与原密码相同"));
        }
        let hash = self.hasher.hash(new_password).map_err(map_port_error)?;
        self.accounts
            .set_password(user_id, &hash)
            .await
            .map_err(map_repo_error)?;
        Ok(())
    }

    /// 登录：校验（验证码 → 查账号 → 验密码），签发可撤销会话令牌。
    ///
    /// 顺序固定不可调换：验证码先于账号查询与密码校验。验证码错误单独提示（校验
    /// 发生在账号查询之前，不泄露账号是否存在）；账号不存在与密码错误仍返回同一条
    /// 401 文案，防止账号枚举。
    pub async fn login(
        &self,
        username: &str,
        password: &str,
        code_key: Option<&str>,
        security_code: Option<&str>,
    ) -> Result<LoginResult, AppError> {
        let invalid = || AppError::coded(ErrorCode::AuthInvalidCredentials, "用户名或密码错误");

        if !self.check_captcha(code_key, security_code).await? {
            // 验证码在账号查询之前校验，单独提示不会泄露账号是否注册。
            return Err(AppError::validation("验证码错误，请重新输入"));
        }

        let account = self
            .accounts
            .find_by_username(username)
            .await
            .map_err(map_repo_error)?;

        let account = match account {
            Some(account) if account.is_active() => account,
            _ => {
                // 等时处理：账号不存在/非 active 与密码错误不可区分。
                self.verify_against_dummy(password);
                return Err(invalid());
            }
        };

        match self.hasher.verify(password, &account.password_hash) {
            Ok(true) => {}
            Ok(false) | Err(PortError::InvalidHash) => return Err(invalid()),
            Err(PortError::Failure(_)) => return Err(AppError::internal("密码校验失败")),
        }

        let token = self.tokens.issue();
        let fingerprint = self
            .tokens
            .fingerprint(&token)
            .map_err(|_| AppError::internal("生成会话失败"))?;
        let expires_at = Utc::now() + ChronoDuration::seconds(self.token_ttl_seconds as i64);

        self.sessions
            .create(&NewSession {
                user_id: account.id,
                token_fingerprint: fingerprint,
                expires_at,
            })
            .await
            .map_err(map_repo_error)?;

        let (user, profile) = self.build_identity(account.id, &account.username).await?;
        Ok(LoginResult {
            access_token: token,
            expires_at,
            user,
            profile,
        })
    }

    /// 注册：校验（验证码 → 用户名/密码规则 → 唯一性），以 Argon2 哈希落库。
    pub async fn register(
        &self,
        username: &str,
        password: &str,
        display_name: Option<&str>,
        code_key: Option<&str>,
        security_code: Option<&str>,
    ) -> Result<RegisterResult, AppError> {
        // 1. 验证码（与登录同一开关）。
        if !self.check_captcha(code_key, security_code).await? {
            return Err(AppError::validation("验证码错误或已过期"));
        }

        // 2. 用户名/密码规则。
        let username = username.trim();
        if username.is_empty() || !username.chars().all(|ch| ch.is_ascii_alphanumeric()) {
            return Err(AppError::validation("用户名仅允许字母与数字且不能为空"));
        }
        if username.len() > 150 {
            return Err(AppError::validation("用户名长度不合法"));
        }
        let password_len = password.chars().count();
        if !(6..=1024).contains(&password_len) {
            return Err(AppError::validation("密码长度需为 6-1024 位"));
        }

        // 3. 唯一性预检（正常路径）。
        if self
            .accounts
            .find_by_username(username)
            .await
            .map_err(map_repo_error)?
            .is_some()
        {
            return Err(AppError::coded(
                ErrorCode::AuthUsernameTaken,
                "用户名已被占用",
            ));
        }

        // 4. 哈希并落库（含默认 student 角色）。
        let password_hash = self
            .hasher
            .hash(password)
            .map_err(|_| AppError::internal("生成密码哈希失败"))?;
        let id = Uuid::new_v4();
        self.accounts
            .create(&NewAccount {
                id,
                username: username.to_string(),
                password_hash,
                display_name: display_name
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
            })
            .await
            .map_err(map_repo_error)?;

        Ok(RegisterResult {
            id,
            username: username.to_string(),
        })
    }

    /// 登出：撤销当前会话（幂等；重复登出仍视为成功）。
    pub async fn logout(&self, token: &str) -> Result<(), AppError> {
        let fingerprint = self
            .tokens
            .fingerprint(token)
            .map_err(|_| AppError::internal("生成会话失败"))?;
        // 幂等：不存在或已撤销均成功。
        let _ = self
            .sessions
            .revoke_by_fingerprint(&fingerprint)
            .await
            .map_err(map_repo_error)?;
        Ok(())
    }

    /// 取当前用户：校验会话有效性并加载身份/资料。
    pub async fn current_user(
        &self,
        token: &str,
    ) -> Result<(CurrentUser, Option<Profile>), AppError> {
        if !self.tokens.is_well_formed(token) {
            // 形态非法：直接在无数据库参与下拒绝为 401。
            return Err(AppError::unauthorized("凭证无效或已过期"));
        }
        let fingerprint = self
            .tokens
            .fingerprint(token)
            .map_err(|_| AppError::internal("生成会话失败"))?;
        let session = self
            .sessions
            .find_by_fingerprint(&fingerprint)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::unauthorized("凭证无效或已过期"))?;

        if !session.is_valid_at(Utc::now()) {
            return Err(AppError::unauthorized("凭证无效或已过期"));
        }

        let account = self
            .accounts
            .find_by_id(session.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::unauthorized("凭证无效或已过期"))?;
        if !account.is_active() {
            return Err(AppError::unauthorized("凭证无效或已过期"));
        }

        let _ = self.sessions.touch_last_used(&fingerprint).await;

        self.build_identity(session.user_id, &account.username)
            .await
    }

    /// 授权判定：本人资源或管理员；否则 403。
    pub fn authorize_resource_access(
        &self,
        actor: &CurrentUser,
        target_user_id: Uuid,
    ) -> Result<(), AppError> {
        if actor.can_access_self(target_user_id) || actor.can_manage_scope() {
            Ok(())
        } else {
            tracing::warn!(
                user_id = %actor.user_id,
                "authorization denied for target resource"
            );
            Err(AppError::forbidden("无权访问该资源"))
        }
    }

    async fn build_identity(
        &self,
        user_id: Uuid,
        username: &str,
    ) -> Result<(CurrentUser, Option<Profile>), AppError> {
        let roles = self
            .identities
            .load_roles(user_id)
            .await
            .map_err(map_repo_error)?;
        let profile = self
            .identities
            .load_profile(user_id)
            .await
            .map_err(map_repo_error)?;

        Ok((
            CurrentUser {
                user_id,
                username: username.to_string(),
                roles,
            },
            profile,
        ))
    }

    /// 校验图形验证码；返回 `Ok(true)` 通过、`Ok(false)` 验证码错误。
    ///
    /// - 开关关闭时不校验（直接通过）。
    /// - 启用但两字段缺失/空白 → 400（缺参，不触库）。
    /// - 验证码不匹配 → `Ok(false)`（由调用方决定文案）。
    async fn check_captcha(
        &self,
        code_key: Option<&str>,
        security_code: Option<&str>,
    ) -> Result<bool, AppError> {
        if !self.captcha_enabled {
            return Ok(true);
        }
        let code_key = code_key.filter(|value| !value.trim().is_empty());
        let security_code = security_code.filter(|value| !value.trim().is_empty());
        let (Some(code_key), Some(security_code)) = (code_key, security_code) else {
            return Err(AppError::validation("图形验证码不能为空"));
        };
        match self.captcha.verify(code_key, security_code).await {
            Ok(valid) => Ok(valid),
            Err(PortError::InvalidHash) => Ok(false),
            Err(PortError::Failure(detail)) => {
                tracing::error!(error = %detail, "captcha verification failed");
                Err(AppError::internal("验证码校验失败"))
            }
        }
    }

    fn verify_against_dummy(&self, password: &str) {
        let dummy = self.dummy_hash.get_or_init(|| {
            self.hasher
                .hash("campuslife-dummy-password")
                .unwrap_or_default()
        });
        let _ = self.hasher.verify(password, dummy);
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 用户名唯一约束冲突（注册竞态）。
        RepoError::Conflict => AppError::coded(ErrorCode::AuthUsernameTaken, "用户名已被占用"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

fn map_port_error(err: PortError) -> AppError {
    tracing::error!(error = ?err, "password hasher failed");
    AppError::internal("服务内部错误")
}

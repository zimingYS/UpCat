//! SQLx 仓储实现（运行时 API，不使用编译期 `query!` 宏）。
//!
//! 连接池缺失（`db=None`）时统一返回 `RepoError::Unavailable`，由上层映射为 503。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::auth::{Account, NewAccount, NewSession, Session};
use crate::domain::ports::{
    AccountRepo, IdentityRepo, ProfileExtras, ProfilePatch, RepoError, RepoResult, SessionRepo,
    StudentFilePatch,
};
use crate::domain::user::{Profile, Role, RoleAssignment, Scope};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    // 连接层失败（不可达/超时/池关闭）视为"数据库不可用"，由上层映射为 503。
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

/// PostgreSQL 唯一约束冲突（SQLSTATE 23505）。
fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

#[derive(Clone)]
pub struct SqlxAccountRepo {
    pool: Option<PgPool>,
}

impl SqlxAccountRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AccountRepo for SqlxAccountRepo {
    async fn find_by_username(&self, username: &str) -> RepoResult<Option<Account>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (Uuid, String, String, String)>(
            "SELECT id, username, password_hash, status FROM users WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(|(id, username, password_hash, status)| Account {
            id,
            username,
            password_hash,
            status,
        }))
    }

    async fn find_by_id(&self, user_id: Uuid) -> RepoResult<Option<Account>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (Uuid, String, String, String)>(
            "SELECT id, username, password_hash, status FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(|(id, username, password_hash, status)| Account {
            id,
            username,
            password_hash,
            status,
        }))
    }

    async fn create(&self, account: &NewAccount) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let inserted = sqlx::query(
            "INSERT INTO users (id, username, password_hash, display_name, status, role) \
             VALUES ($1, $2, $3, $4, 'active', 'student')",
        )
        .bind(account.id)
        .bind(&account.username)
        .bind(&account.password_hash)
        .bind(account.display_name.as_deref())
        .execute(&mut *tx)
        .await;
        match inserted {
            Ok(_) => {}
            // 用户名唯一约束冲突：交由上层映射为 409。
            Err(err) if is_unique_violation(&err) => return Err(RepoError::Conflict),
            Err(err) => return Err(map_db_error(err)),
        }

        // 新账号默认 student 角色（0011 起 role 存 users.role 单列，user_roles 已删除）。

        // 注册即建学籍档案（平台仅服务一所学校，无需绑定学校）并分配学号 992626XX。
        // 查已有 992626 开头学号的最大序号，+1 分配新学号。
        let next_no: String = sqlx::query_scalar(
            "SELECT COALESCE(
                (SELECT '992626' || LPAD((MAX(CAST(SUBSTRING(student_no, 7) AS integer)) + 1)::text, 2, '0')
                 FROM student_profiles WHERE student_no LIKE '992626%'),
                '99262601'
            )",
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query("INSERT INTO student_profiles (user_id, student_no) VALUES ($1, $2)")
            .bind(account.id)
            .bind(&next_no)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn update_profile(&self, user_id: Uuid, patch: &ProfilePatch) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        // COALESCE 只更新显式传入（Some）的字段；文本空串清空为 NULL。
        sqlx::query(
            "UPDATE users SET \
                display_name = COALESCE(CASE WHEN $2::text IS NULL THEN display_name \
                    ELSE NULLIF($2, '') END, display_name), \
                email = CASE WHEN $3::text IS NULL THEN email ELSE NULLIF($3, '') END, \
                phone = CASE WHEN $4::text IS NULL THEN phone ELSE NULLIF($4, '') END, \
                gender = CASE WHEN $5::text IS NULL THEN gender ELSE NULLIF($5, '') END, \
                age = COALESCE($6, age), \
                bio = CASE WHEN $7::text IS NULL THEN bio ELSE NULLIF($7, '') END, \
                updated_at = now() \
             WHERE id = $1",
        )
        .bind(user_id)
        .bind(patch.display_name.as_deref())
        .bind(patch.email.as_deref())
        .bind(patch.phone.as_deref())
        .bind(patch.gender.as_deref())
        .bind(patch.age)
        .bind(patch.bio.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    /// 学籍档案 upsert：行不存在则以传入值建行（student_no 缺省空串占位），
    /// 存在则只覆盖显式传入（Some）的字段；文本空串清空，skill_tags 整体替换。
    async fn update_student_file(&self, user_id: Uuid, patch: &StudentFilePatch) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "INSERT INTO student_profiles \
                 (user_id, student_no, grade, class_name, major, gpa, goal_direction, skill_tags) \
             VALUES ($1, COALESCE($2, ''), \
                     CASE WHEN $3::text IS NULL THEN NULL ELSE NULLIF($3, '') END, \
                     CASE WHEN $4::text IS NULL THEN NULL ELSE NULLIF($4, '') END, \
                     CASE WHEN $5::text IS NULL THEN NULL ELSE NULLIF($5, '') END, \
                     CASE WHEN $6::text IS NULL THEN NULL ELSE NULLIF($6, '')::numeric END, \
                     CASE WHEN $7::text IS NULL THEN NULL ELSE NULLIF($7, '') END, \
                     COALESCE($8, '{}')) \
             ON CONFLICT (user_id) DO UPDATE SET \
                 student_no = CASE WHEN $2::text IS NULL THEN student_profiles.student_no ELSE $2 END, \
                 grade = CASE WHEN $3::text IS NULL THEN student_profiles.grade ELSE NULLIF($3, '') END, \
                 class_name = CASE WHEN $4::text IS NULL THEN student_profiles.class_name ELSE NULLIF($4, '') END, \
                 major = CASE WHEN $5::text IS NULL THEN student_profiles.major ELSE NULLIF($5, '') END, \
                 gpa = CASE WHEN $6::text IS NULL THEN student_profiles.gpa ELSE NULLIF($6, '')::numeric END, \
                 goal_direction = CASE WHEN $7::text IS NULL THEN student_profiles.goal_direction ELSE NULLIF($7, '') END, \
                 skill_tags = CASE WHEN $8::text[] IS NULL THEN student_profiles.skill_tags ELSE $8 END, \
                 updated_at = now()",
        )
        .bind(user_id)
        .bind(patch.student_no.as_deref())
        .bind(patch.grade.as_deref())
        .bind(patch.class_name.as_deref())
        .bind(patch.major.as_deref())
        .bind(patch.gpa.as_deref())
        .bind(patch.goal_direction.as_deref())
        .bind(patch.skill_tags.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        // 年级 / 班级 / 专业同步进标签字典：学生填了新值也能立刻被其他端选到，
        // 报告范围选择器与管理端「标签管理」共用这一份口径（已存在则跳过）。
        sqlx::query(
            "INSERT INTO tags (name, slug, kind, color, sort, enabled) \
             SELECT v.name, v.name, v.kind, v.color, 100, true \
             FROM (VALUES ($1::text, 'grade', '#409EFF'), \
                          ($2::text, 'class', '#67C23A'), \
                          ($3::text, 'major', '#E6A23C')) AS v(name, kind, color) \
             WHERE v.name IS NOT NULL AND btrim(v.name) <> '' \
             ON CONFLICT (kind, slug) DO NOTHING",
        )
        .bind(patch.grade.as_deref())
        .bind(patch.class_name.as_deref())
        .bind(patch.major.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn set_password(&self, user_id: Uuid, password_hash: &str) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query("UPDATE users SET password_hash = $2, updated_at = now() WHERE id = $1")
            .bind(user_id)
            .bind(password_hash)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(())
    }

    async fn profile_extras(&self, user_id: Uuid) -> RepoResult<ProfileExtras> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<
            _,
            (
                Option<String>,
                Option<String>,
                Option<String>,
                Option<i16>,
                Option<String>,
                Option<String>,
                Option<DateTime<Utc>>,
            ),
        >(
            "SELECT email, phone, gender, age, bio, avatar_url, created_at FROM users WHERE id = $1"
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row
            .map(
                |(email, phone, gender, age, bio, avatar_url, created_at)| ProfileExtras {
                    email,
                    phone,
                    gender,
                    age,
                    bio,
                    avatar_url,
                    created_at,
                },
            )
            .unwrap_or_default())
    }

    async fn update_avatar(&self, user_id: Uuid, url: Option<&str>) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query("UPDATE users SET avatar_url = $2, updated_at = now() WHERE id = $1")
            .bind(user_id)
            .bind(url)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct SqlxSessionRepo {
    pool: Option<PgPool>,
}

impl SqlxSessionRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SessionRepo for SqlxSessionRepo {
    async fn create(&self, session: &NewSession) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "INSERT INTO auth_sessions (user_id, token_fingerprint, expires_at) VALUES ($1, $2, $3)",
        )
        .bind(session.user_id)
        .bind(&session.token_fingerprint)
        .bind(session.expires_at)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn find_by_fingerprint(&self, fingerprint: &str) -> RepoResult<Option<Session>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (Uuid, Uuid, DateTime<Utc>, Option<DateTime<Utc>>)>(
            "SELECT id, user_id, expires_at, revoked_at FROM auth_sessions WHERE token_fingerprint = $1",
        )
        .bind(fingerprint)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(|(id, user_id, expires_at, revoked_at)| Session {
            id,
            user_id,
            expires_at,
            revoked_at,
        }))
    }

    async fn revoke_by_fingerprint(&self, fingerprint: &str) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE auth_sessions SET revoked_at = now() WHERE token_fingerprint = $1 AND revoked_at IS NULL",
        )
        .bind(fingerprint)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn touch_last_used(&self, fingerprint: &str) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query("UPDATE auth_sessions SET last_used_at = now() WHERE token_fingerprint = $1")
            .bind(fingerprint)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct SqlxIdentityRepo {
    pool: Option<PgPool>,
}

impl SqlxIdentityRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl IdentityRepo for SqlxIdentityRepo {
    async fn load_roles(&self, user_id: Uuid) -> RepoResult<Vec<RoleAssignment>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 0011 起 role 存 users.role 单列（迁移时已从 user_roles 回填）。
        let role: Option<String> = sqlx::query_scalar("SELECT role FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?
            .flatten();
        Ok(role
            .and_then(|role| Role::from_label(&role))
            .map(|role| RoleAssignment {
                role,
                scope: Scope {
                    scope_type: "self".to_string(),
                    scope_id: None,
                },
            })
            .into_iter()
            .collect())
    }

    async fn load_profile(&self, user_id: Uuid) -> RepoResult<Option<Profile>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<
            _,
            (
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
                Vec<String>,
                Option<String>,
            ),
        >(
            "SELECT sp.student_no, sp.college, sp.major, sp.grade, u.display_name, \
                    sp.class_name, CAST(sp.gpa AS text), sp.goal_direction, COALESCE(sp.skill_tags, '{}'), \
                    COALESCE(NULLIF(ad.display_name, ''), ad.username) \
             FROM users u \
             LEFT JOIN student_profiles sp ON sp.user_id = u.id \
             LEFT JOIN users ad ON ad.id = u.advisor_id \
             WHERE u.id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.map(
            |(
                student_no,
                college,
                major,
                grade,
                display_name,
                class_name,
                gpa,
                goal_direction,
                skill_tags,
                advisor_name,
            )| Profile {
                student_no,
                display_name,
                college,
                major,
                grade,
                class_name,
                gpa,
                goal_direction,
                skill_tags,
                advisor_name,
            },
        ))
    }
}

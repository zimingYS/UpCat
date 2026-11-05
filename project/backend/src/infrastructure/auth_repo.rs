//! SQLx 仓储实现（运行时 API，不使用编译期 `query!` 宏）。
//!
//! 连接池缺失（`db=None`）时统一返回 `RepoError::Unavailable`，由上层映射为 503。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::auth::{Account, NewAccount, NewSession, Session};
use crate::domain::ports::{AccountRepo, IdentityRepo, RepoError, RepoResult, SessionRepo};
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
            "INSERT INTO users (id, username, password_hash, display_name, status) VALUES ($1, $2, $3, $4, 'active')",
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

        // 新账号默认授予 student（self 范围）角色。
        sqlx::query(
            "INSERT INTO user_roles (id, user_id, role, scope_type, scope_id) \
             VALUES ($1, $2, 'student', 'self', NULL)",
        )
        .bind(Uuid::new_v4())
        .bind(account.id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        // 自动绑定默认学校（取第一条 school 记录）并分配学号 992626XX。
        let school_id: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM schools ORDER BY created_at LIMIT 1",
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        if let Some(sid) = school_id {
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

            sqlx::query(
                "INSERT INTO student_profiles (user_id, student_no, school_id) VALUES ($1, $2, $3)",
            )
            .bind(account.id)
            .bind(&next_no)
            .bind(sid)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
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
        let rows = sqlx::query_as::<_, (String, String, Option<Uuid>)>(
            "SELECT role, scope_type, scope_id FROM user_roles WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .filter_map(|(role, scope_type, scope_id)| {
                // 非受控角色一律忽略。
                Role::from_str(&role).map(|role| RoleAssignment {
                    role,
                    scope: Scope {
                        scope_type,
                        scope_id,
                    },
                })
            })
            .collect())
    }

    async fn load_profile(&self, user_id: Uuid) -> RepoResult<Option<Profile>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (
            Option<String>,
            Option<Uuid>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        )>(
            "SELECT sp.student_no, sp.school_id, sp.college, sp.major, sp.grade, u.display_name \
             FROM student_profiles sp \
             JOIN users u ON u.id = sp.user_id \
             WHERE sp.user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(
            row.map(|(student_no, school_id, college, major, grade, display_name)| Profile {
                student_no,
                display_name,
                school_id,
                campus_id: None,
                college,
                major,
                grade,
            }),
        )
    }
}

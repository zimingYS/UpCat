//! 用户管理 SQLx 仓储实现。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::user_manage::{CreateUserCmd, UpdateUserCmd, UserListFilter, UserManageRepo, UserRecord};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

const VALID_ROLES: &[&str] = &["student", "service_admin", "knowledge_admin", "system_admin"];

#[derive(Clone)]
pub struct SqlxUserManageRepo {
    pool: Option<PgPool>,
}

impl SqlxUserManageRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserManageRepo for SqlxUserManageRepo {
    async fn list(&self, filter: &UserListFilter) -> RepoResult<Vec<UserRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;

        let rows = sqlx::query_as::<_, (
            Uuid, String, Option<String>, Option<String>, Vec<String>, Option<Uuid>, Option<String>, String, DateTime<Utc>,
        )>(
            "SELECT u.id, u.username, u.display_name,
                    sp.student_no,
                    COALESCE(
                        (SELECT array_agg(r.role) FROM user_roles r WHERE r.user_id = u.id),
                        ARRAY[]::text[]
                    ) AS roles,
                    sp.school_id,
                    s.name AS school_name,
                    u.status, u.created_at
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             LEFT JOIN schools s ON s.id = sp.school_id
             WHERE ($1::text IS NULL OR u.username ILIKE '%' || $1 || '%' OR u.display_name ILIKE '%' || $1 || '%')
               AND ($2::text IS NULL OR EXISTS (SELECT 1 FROM user_roles r WHERE r.user_id = u.id AND r.role = $2))
             ORDER BY u.created_at DESC
             LIMIT $3 OFFSET $4",
        )
        .bind(filter.search.as_deref())
        .bind(filter.role.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows.into_iter().map(|(id, username, display_name, student_no, roles, school_id, school_name, status, created_at)| {
            UserRecord { id, username, display_name, student_no, roles, school_id, school_name, status, created_at }
        }).collect())
    }

    async fn count(&self, filter: &UserListFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users u
             WHERE ($1::text IS NULL OR u.username ILIKE '%' || $1 || '%' OR u.display_name ILIKE '%' || $1 || '%')
               AND ($2::text IS NULL OR EXISTS (SELECT 1 FROM user_roles r WHERE r.user_id = u.id AND r.role = $2))",
        )
        .bind(filter.search.as_deref())
        .bind(filter.role.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(count)
    }

    async fn create(&self, cmd: &CreateUserCmd) -> RepoResult<UserRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let user_id: Uuid = sqlx::query_scalar(
            "INSERT INTO users (username, password_hash, display_name, status)
             VALUES ($1, $2, $3, 'active')
             RETURNING id",
        )
        .bind(&cmd.username)
        .bind(&cmd.password_hash)
        .bind(cmd.display_name.as_deref())
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| if is_unique_violation(&e) { RepoError::Conflict } else { map_db_error(e) })?;

        for role in &cmd.roles {
            if !VALID_ROLES.contains(&role.as_str()) {
                continue;
            }
            let (scope_type, scope_id) = if role == "student" {
                ("self", cmd.school_id)
            } else {
                ("global", None as Option<Uuid>)
            };
            sqlx::query(
                "INSERT INTO user_roles (user_id, role, scope_type, scope_id)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (user_id, role, scope_type, scope_id) DO NOTHING",
            )
            .bind(user_id)
            .bind(role)
            .bind(scope_type)
            .bind(scope_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        if let Some(student_no) = &cmd.student_no {
            sqlx::query(
                "INSERT INTO student_profiles (user_id, student_no, school_id)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (user_id) DO UPDATE
                 SET student_no = EXCLUDED.student_no, school_id = EXCLUDED.school_id, updated_at = now()",
            )
            .bind(user_id)
            .bind(student_no)
            .bind(cmd.school_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        self.fetch_one(pool, user_id).await
    }

    async fn update(&self, id: Uuid, cmd: &UpdateUserCmd) -> RepoResult<UserRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let updated = sqlx::query(
            "UPDATE users SET
                display_name = COALESCE($2, display_name),
                password_hash = COALESCE($3, password_hash),
                updated_at = now()
             WHERE id = $1",
        )
        .bind(id)
        .bind(cmd.display_name.as_deref())
        .bind(cmd.password_hash.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if updated.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }

        if let Some(roles) = &cmd.roles {
            sqlx::query("DELETE FROM user_roles WHERE user_id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(map_db_error)?;
            for role in roles {
                if !VALID_ROLES.contains(&role.as_str()) {
                    continue;
                }
                let (scope_type, scope_id) = if role == "student" {
                    ("self", cmd.school_id)
                } else {
                    ("global", None as Option<Uuid>)
                };
                sqlx::query(
                    "INSERT INTO user_roles (user_id, role, scope_type, scope_id)
                     VALUES ($1, $2, $3, $4)",
                )
                .bind(id)
                .bind(role)
                .bind(scope_type)
                .bind(scope_id)
                .execute(&mut *tx)
                .await
                .map_err(map_db_error)?;
            }
        }

        if cmd.student_no.is_some() || cmd.school_id.is_some() {
            sqlx::query(
                "INSERT INTO student_profiles (user_id, student_no, school_id)
                 VALUES ($1, COALESCE($2, ''), $3)
                 ON CONFLICT (user_id) DO UPDATE
                 SET student_no = COALESCE($2, student_profiles.student_no),
                     school_id = COALESCE($3, student_profiles.school_id),
                     updated_at = now()",
            )
            .bind(id)
            .bind(cmd.student_no.as_deref())
            .bind(cmd.school_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        self.fetch_one(pool, id).await
    }

    async fn toggle_status(&self, id: Uuid) -> RepoResult<UserRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE users SET status = CASE WHEN status = 'active' THEN 'disabled' ELSE 'active' END, updated_at = now()
             WHERE id = $1",
        )
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        self.fetch_one(pool, id).await
    }

    async fn delete(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }
}

impl SqlxUserManageRepo {
    async fn fetch_one(&self, pool: &PgPool, user_id: Uuid) -> RepoResult<UserRecord> {
        let row = sqlx::query_as::<_, (
            Uuid, String, Option<String>, Option<String>, Vec<String>, Option<Uuid>, Option<String>, String, DateTime<Utc>,
        )>(
            "SELECT u.id, u.username, u.display_name,
                    sp.student_no,
                    COALESCE(
                        (SELECT array_agg(r.role) FROM user_roles r WHERE r.user_id = u.id),
                        ARRAY[]::text[]
                    ) AS roles,
                    sp.school_id,
                    s.name AS school_name,
                    u.status, u.created_at
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             LEFT JOIN schools s ON s.id = sp.school_id
             WHERE u.id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        row.map(|(id, username, display_name, student_no, roles, school_id, school_name, status, created_at)| {
            UserRecord { id, username, display_name, student_no, roles, school_id, school_name, status, created_at }
        })
        .ok_or(RepoError::NotFound)
    }
}
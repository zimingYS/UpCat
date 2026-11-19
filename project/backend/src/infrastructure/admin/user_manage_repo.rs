//! 用户管理 SQLx 仓储实现。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::user_manage::{
    CreateUserCmd, DestinationInfoRecord, StudentDetailRecord, StudentFilter, StudentRecord,
    StudentSummary, StudyTargetRecord, TeacherRecord, UpdateUserCmd, UserListFilter,
    UserManageRepo, UserRecord,
};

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

const VALID_ROLES: &[&str] = &["student", "teacher", "admin"];

/// 学生名单行（字段名与 SQL 列别名一一对应）。
#[derive(sqlx::FromRow)]
struct StudentRow {
    id: Uuid,
    username: String,
    display_name: Option<String>,
    student_no: Option<String>,
    grade: Option<String>,
    major: Option<String>,
    college: Option<String>,
    class_name: Option<String>,
    gpa: Option<f64>,
    status: String,
    avatar_url: Option<String>,
    dest_status: Option<String>,
    dest_summary: Option<String>,
    dest_kind: Option<String>,
    advisor_id: Option<Uuid>,
    advisor_name: Option<String>,
    created_at: DateTime<Utc>,
}

/// 学生详情的基础行（账号 + 学籍 + 指导老师）。
#[derive(sqlx::FromRow)]
struct StudentBaseRow {
    id: Uuid,
    username: String,
    display_name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    student_no: Option<String>,
    grade: Option<String>,
    class_name: Option<String>,
    major: Option<String>,
    college: Option<String>,
    gpa: Option<f64>,
    goal_direction: Option<String>,
    skill_tags: Option<Vec<String>>,
    bio: Option<String>,
    avatar_url: Option<String>,
    advisor_id: Option<Uuid>,
    advisor_name: Option<String>,
}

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
            Uuid, String, Option<String>, Option<String>, Vec<String>, Option<String>, Option<String>, String, Option<String>, DateTime<Utc>,
        )>(
            "SELECT u.id, u.username, u.display_name,
                    sp.student_no,
                    CASE WHEN u.role IS NOT NULL THEN ARRAY[u.role] ELSE ARRAY[]::text[] END AS roles,
                    u.email, u.phone,
                    u.status, u.avatar_url, u.created_at
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             WHERE ($1::text IS NULL OR u.username ILIKE '%' || $1 || '%' OR u.display_name ILIKE '%' || $1 || '%'
                    OR u.email ILIKE '%' || $1 || '%')
               AND ($2::text IS NULL OR u.role = $2)
               AND ($3::text IS NULL OR u.status = $3)
             ORDER BY u.created_at DESC
             LIMIT $4 OFFSET $5",
        )
        .bind(filter.search.as_deref())
        .bind(filter.role.as_deref())
        .bind(filter.status.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(
                |(
                    id,
                    username,
                    display_name,
                    student_no,
                    roles,
                    email,
                    phone,
                    status,
                    avatar_url,
                    created_at,
                )| {
                    UserRecord {
                        id,
                        username,
                        display_name,
                        student_no,
                        roles,
                        email,
                        phone,
                        status,
                        avatar_url,
                        created_at,
                    }
                },
            )
            .collect())
    }

    async fn count(&self, filter: &UserListFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users u
             WHERE ($1::text IS NULL OR u.username ILIKE '%' || $1 || '%' OR u.display_name ILIKE '%' || $1 || '%'
                    OR u.email ILIKE '%' || $1 || '%')
               AND ($2::text IS NULL OR u.role = $2)
               AND ($3::text IS NULL OR u.status = $3)",
        )
        .bind(filter.search.as_deref())
        .bind(filter.role.as_deref())
        .bind(filter.status.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(count)
    }

    async fn create(&self, cmd: &CreateUserCmd) -> RepoResult<UserRecord> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let primary_role = cmd
            .roles
            .iter()
            .find(|r| VALID_ROLES.contains(&r.as_str()))
            .cloned()
            .unwrap_or_else(|| "student".to_string());
        let user_id: Uuid = sqlx::query_scalar(
            "INSERT INTO users (username, password_hash, display_name, status, role, email, phone)
             VALUES ($1, $2, $3, 'active', $4, $5, $6)
             RETURNING id",
        )
        .bind(&cmd.username)
        .bind(&cmd.password_hash)
        .bind(cmd.display_name.as_deref())
        .bind(primary_role)
        .bind(cmd.email.as_deref())
        .bind(cmd.phone.as_deref())
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            if is_unique_violation(&e) {
                RepoError::Conflict
            } else {
                map_db_error(e)
            }
        })?;

        if let Some(student_no) = &cmd.student_no {
            sqlx::query(
                "INSERT INTO student_profiles (user_id, student_no)
                 VALUES ($1, $2)
                 ON CONFLICT (user_id) DO UPDATE
                 SET student_no = EXCLUDED.student_no, updated_at = now()",
            )
            .bind(user_id)
            .bind(student_no)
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
                email = COALESCE($4, email),
                phone = COALESCE($5, phone),
                updated_at = now()
             WHERE id = $1",
        )
        .bind(id)
        .bind(cmd.display_name.as_deref())
        .bind(cmd.password_hash.as_deref())
        .bind(cmd.email.as_deref())
        .bind(cmd.phone.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if updated.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }

        if let Some(roles) = &cmd.roles {
            let primary_role = roles
                .iter()
                .find(|r| VALID_ROLES.contains(&r.as_str()))
                .cloned()
                .unwrap_or_else(|| "student".to_string());
            sqlx::query("UPDATE users SET role = $2, updated_at = now() WHERE id = $1")
                .bind(id)
                .bind(primary_role)
                .execute(&mut *tx)
                .await
                .map_err(map_db_error)?;
        }

        if let Some(student_no) = &cmd.student_no {
            sqlx::query(
                "INSERT INTO student_profiles (user_id, student_no)
                 VALUES ($1, $2)
                 ON CONFLICT (user_id) DO UPDATE
                 SET student_no = EXCLUDED.student_no, updated_at = now()",
            )
            .bind(id)
            .bind(student_no)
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

    async fn list_students(&self, filter: &StudentFilter) -> RepoResult<Vec<StudentRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;

        // 学生名单 = users(role='student') LEFT JOIN 学生档案：
        // 未建档案的学生也要出现（学号/年级为空），否则会「名单里少人」。
        let rows = sqlx::query_as::<_, StudentRow>(
            "SELECT u.id, u.username, u.display_name,
                    sp.student_no, sp.grade, sp.major, sp.college, sp.class_name,
                    sp.gpa::float8 AS gpa,
                    u.status,
                    u.avatar_url,
                    co.status AS dest_status,
                    CASE WHEN co.id IS NULL THEN NULL
                         WHEN co.kind = 'further_study' THEN COALESCE(ci.name, co.company)
                         ELSE COALESCE(co.company, ci.name) END AS dest_summary,
                    co.kind AS dest_kind,
                    u.advisor_id,
                    COALESCE(NULLIF(adv.display_name, ''), adv.username) AS advisor_name,
                    u.created_at
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             LEFT JOIN users adv ON adv.id = u.advisor_id
             LEFT JOIN career_outcomes co ON co.student_id = u.id
             LEFT JOIN institutions ci ON ci.id = co.institution_id
             WHERE u.role = 'student'
               AND ($1::text IS NULL
                    OR u.username ILIKE '%' || $1 || '%'
                    OR u.display_name ILIKE '%' || $1 || '%'
                    OR sp.student_no ILIKE '%' || $1 || '%')
               AND ($2::text IS NULL OR sp.grade = $2)
               AND ($3::text IS NULL OR u.status = $3)
               AND ($4::text IS NULL OR sp.class_name = $4)
               AND ($5::text IS NULL
                    OR ($5 = 'none' AND co.id IS NULL)
                    OR ($5 <> 'none' AND co.status = $5))
               AND ($6::uuid IS NULL OR u.advisor_id = $6)
             ORDER BY NULLIF(sp.student_no, '') NULLS LAST, u.created_at DESC
             LIMIT $7 OFFSET $8",
        )
        .bind(filter.search.as_deref())
        .bind(filter.grade.as_deref())
        .bind(filter.status.as_deref())
        .bind(filter.class_name.as_deref())
        .bind(filter.dest_status.as_deref())
        .bind(filter.advisor_id)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(|r| StudentRecord {
                user_id: r.id,
                username: r.username,
                display_name: r.display_name,
                student_no: r.student_no,
                grade: r.grade,
                major: r.major,
                college: r.college,
                class_name: r.class_name,
                gpa: r.gpa,
                status: r.status,
                avatar_url: r.avatar_url,
                advisor_id: r.advisor_id,
                advisor_name: r.advisor_name,
                dest_status: r.dest_status,
                dest_summary: r.dest_summary,
                dest_kind: r.dest_kind,
                created_at: r.created_at,
            })
            .collect())
    }

    async fn count_students(&self, filter: &StudentFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             LEFT JOIN career_outcomes co ON co.student_id = u.id
             WHERE u.role = 'student'
               AND ($1::text IS NULL
                    OR u.username ILIKE '%' || $1 || '%'
                    OR u.display_name ILIKE '%' || $1 || '%'
                    OR sp.student_no ILIKE '%' || $1 || '%')
               AND ($2::text IS NULL OR sp.grade = $2)
               AND ($3::text IS NULL OR u.status = $3)
               AND ($4::text IS NULL OR sp.class_name = $4)
               AND ($5::text IS NULL
                    OR ($5 = 'none' AND co.id IS NULL)
                    OR ($5 <> 'none' AND co.status = $5))
               AND ($6::uuid IS NULL OR u.advisor_id = $6)",
        )
        .bind(filter.search.as_deref())
        .bind(filter.grade.as_deref())
        .bind(filter.status.as_deref())
        .bind(filter.class_name.as_deref())
        .bind(filter.dest_status.as_deref())
        .bind(filter.advisor_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(count)
    }

    async fn student_grades(&self, advisor_id: Option<Uuid>) -> RepoResult<Vec<String>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let grades: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT sp.grade
             FROM users u
             JOIN student_profiles sp ON sp.user_id = u.id
             WHERE u.role = 'student' AND sp.grade IS NOT NULL AND sp.grade <> ''
               AND ($1::uuid IS NULL OR u.advisor_id = $1)
             ORDER BY sp.grade DESC",
        )
        .bind(advisor_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(grades)
    }

    async fn student_classes(&self, advisor_id: Option<Uuid>) -> RepoResult<Vec<String>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let classes: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT sp.class_name
             FROM users u
             JOIN student_profiles sp ON sp.user_id = u.id
             WHERE u.role = 'student' AND sp.class_name IS NOT NULL AND sp.class_name <> ''
               AND ($1::uuid IS NULL OR u.advisor_id = $1)
             ORDER BY sp.class_name",
        )
        .bind(advisor_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(classes)
    }

    async fn student_summary(&self, advisor_id: Option<Uuid>) -> RepoResult<StudentSummary> {
        let pool = pool_or_unavailable(&self.pool)?;
        let (
            total,
            active,
            with_gpa,
            avg_gpa,
            dest_pending,
            dest_confirmed,
            dest_unregistered,
            classes,
        ): (i64, i64, i64, f64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT COUNT(*),
                    COUNT(*) FILTER (WHERE u.status = 'active'),
                    COUNT(*) FILTER (WHERE sp.gpa IS NOT NULL),
                    COALESCE(AVG(sp.gpa)::float8, 0),
                    COUNT(*) FILTER (WHERE co.status = 'pending'),
                    COUNT(*) FILTER (WHERE co.status = 'confirmed'),
                    COUNT(*) FILTER (WHERE co.id IS NULL),
                    COUNT(DISTINCT NULLIF(btrim(sp.class_name), ''))
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             LEFT JOIN career_outcomes co ON co.student_id = u.id
             WHERE u.role = 'student'
               AND ($1::uuid IS NULL OR u.advisor_id = $1)",
        )
        .bind(advisor_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(StudentSummary {
            total,
            active,
            with_gpa,
            // 保留两位，避免把 3.7000000000000002 这种浮点噪声送到页面
            avg_gpa: (avg_gpa * 100.0).round() / 100.0,
            dest_pending,
            dest_confirmed,
            dest_unregistered,
            classes,
        })
    }

    async fn student_detail(&self, user_id: Uuid) -> RepoResult<Option<StudentDetailRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;

        // 1) 账号 + 学籍档案
        let base: Option<StudentBaseRow> = sqlx::query_as(
            "SELECT u.id, u.username, u.display_name, u.email, u.phone,
                    sp.student_no, sp.grade, sp.class_name, sp.major, sp.college,
                    sp.gpa::float8 AS gpa, sp.goal_direction, sp.skill_tags, sp.bio,
                    u.avatar_url, u.advisor_id,
                    COALESCE(NULLIF(adv.display_name, ''), adv.username) AS advisor_name
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             LEFT JOIN users adv ON adv.id = u.advisor_id
             WHERE u.id = $1 AND u.role = 'student'",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        let StudentBaseRow {
            id: uid,
            username,
            display_name,
            email,
            phone,
            student_no,
            grade,
            class_name,
            major,
            college,
            gpa,
            goal_direction,
            skill_tags,
            bio,
            avatar_url,
            advisor_id,
            advisor_name,
        } = match base {
            Some(row) => row,
            None => return Ok(None),
        };

        // 2) 最近一次霍兰德测评代码
        let holland_code: Option<String> = sqlx::query_scalar(
            "SELECT code FROM holland_results
             WHERE student_id = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

        // 3) 升学目标（含目标院校名）
        let target_rows: Vec<(
            String,
            String,
            Option<String>,
            Option<String>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT st.kind, st.status, st.note, i.name, st.created_at
                 FROM study_targets st
                 LEFT JOIN institutions i ON i.id = st.institution_id
                 WHERE st.student_id = $1
                 ORDER BY st.created_at DESC",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        let targets = target_rows
            .into_iter()
            .map(
                |(kind, status, note, institution_name, created_at)| StudyTargetRecord {
                    kind,
                    status,
                    note,
                    institution_name,
                    created_at,
                },
            )
            .collect();

        // 4) 去向登记（一学生最多一条）
        let outcome: Option<(
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<DateTime<Utc>>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT co.kind, co.status, co.company, ci.name, co.position,
                    co.reject_reason, co.confirmed_at, co.updated_at
             FROM career_outcomes co
             LEFT JOIN institutions ci ON ci.id = co.institution_id
             WHERE co.student_id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        let destination = outcome.map(
            |(
                kind,
                status,
                company,
                institution_name,
                position,
                reject_reason,
                confirmed_at,
                updated_at,
            )| {
                DestinationInfoRecord {
                    kind,
                    status,
                    company,
                    institution_name,
                    position,
                    reject_reason,
                    confirmed_at,
                    updated_at,
                }
            },
        );

        Ok(Some(StudentDetailRecord {
            user_id: uid,
            username,
            display_name,
            email,
            phone,
            avatar_url,
            advisor_id,
            advisor_name,
            student_no,
            grade,
            class_name,
            major,
            college,
            gpa,
            goal_direction,
            skill_tags: skill_tags.unwrap_or_default(),
            bio,
            holland_code,
            targets,
            destination,
        }))
    }

    async fn list_teachers(&self) -> RepoResult<Vec<TeacherRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows: Vec<(Uuid, String, Option<String>, Option<String>, i64)> = sqlx::query_as(
            "SELECT t.id, t.username, t.display_name, t.avatar_url,
                    COUNT(s.id) AS student_count
             FROM users t
             LEFT JOIN users s ON s.advisor_id = t.id AND s.role = 'student'
             WHERE t.role = 'teacher'
             GROUP BY t.id, t.username, t.display_name, t.avatar_url, t.created_at
             ORDER BY t.created_at",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(id, username, display_name, avatar_url, student_count)| TeacherRecord {
                    id,
                    username,
                    display_name,
                    avatar_url,
                    student_count,
                },
            )
            .collect())
    }

    async fn set_advisor(&self, student_id: Uuid, advisor_id: Option<Uuid>) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 老师必须是 teacher 角色；传 None 表示解除绑定。
        let result = sqlx::query(
            "UPDATE users u
             SET advisor_id = $2, updated_at = now()
             WHERE u.id = $1 AND u.role = 'student'
               AND ($2::uuid IS NULL
                    OR EXISTS (SELECT 1 FROM users t WHERE t.id = $2 AND t.role = 'teacher'))",
        )
        .bind(student_id)
        .bind(advisor_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn assign_advisor_by_class(
        &self,
        grade: &str,
        class_name: &str,
        advisor_id: Option<Uuid>,
    ) -> RepoResult<u64> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 班主任制：同年级同班级的学生统一归一位老师，便于「我的学生/我的班级」对齐。
        let result = sqlx::query(
            "UPDATE users u
             SET advisor_id = $3, updated_at = now()
             FROM student_profiles sp
             WHERE sp.user_id = u.id
               AND u.role = 'student'
               AND sp.grade = $1
               AND sp.class_name = $2
               AND ($3::uuid IS NULL
                    OR EXISTS (SELECT 1 FROM users t WHERE t.id = $3 AND t.role = 'teacher'))",
        )
        .bind(grade)
        .bind(class_name)
        .bind(advisor_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(result.rows_affected())
    }
}

impl SqlxUserManageRepo {
    async fn fetch_one(&self, pool: &PgPool, user_id: Uuid) -> RepoResult<UserRecord> {
        let row = sqlx::query_as::<_, (
            Uuid, String, Option<String>, Option<String>, Vec<String>, Option<String>, Option<String>, String, Option<String>, DateTime<Utc>,
        )>(
            "SELECT u.id, u.username, u.display_name,
                    sp.student_no,
                    CASE WHEN u.role IS NOT NULL THEN ARRAY[u.role] ELSE ARRAY[]::text[] END AS roles,
                    u.email, u.phone,
                    u.status, u.avatar_url, u.created_at
             FROM users u
             LEFT JOIN student_profiles sp ON sp.user_id = u.id
             WHERE u.id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        row.map(
            |(
                id,
                username,
                display_name,
                student_no,
                roles,
                email,
                phone,
                status,
                avatar_url,
                created_at,
            )| {
                UserRecord {
                    id,
                    username,
                    display_name,
                    student_no,
                    roles,
                    email,
                    phone,
                    status,
                    avatar_url,
                    created_at,
                }
            },
        )
        .ok_or(RepoError::NotFound)
    }
}

//! 课表仓储实现（SQLx **运行时** API，不使用编译期 `query!` 宏）。
//!
//! 与 `auth_repo.rs` 同构：`db=None` 或连接层失败统一返回 `RepoError::Unavailable`（映射 503）；
//! 全部 SQL 使用参数绑定，不做字符串拼接；仅只读查询。

use async_trait::async_trait;
use chrono::{NaiveDate, NaiveTime};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{
    CourseScheduleRepo, RepoError, RepoResult, SectionTimeRepo, SemesterRepo,
};
use crate::domain::schedule::{CourseSchedule, SectionTime, Semester, WeekType};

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

/// `course_schedules` 行映射（基础设施内部使用，绝不作为 API 响应）。
#[derive(sqlx::FromRow)]
struct CourseRow {
    id: Uuid,
    student_id: Uuid,
    semester_id: Uuid,
    course_name: String,
    teacher: Option<String>,
    weekday: i16,
    start_section: i32,
    end_section: i32,
    start_week: i32,
    end_week: i32,
    week_type: String,
    classroom: Option<String>,
}

#[derive(Clone)]
pub struct SqlxSemesterRepo {
    pool: Option<PgPool>,
}

impl SqlxSemesterRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SemesterRepo for SqlxSemesterRepo {
    async fn find_current_on(&self, date: NaiveDate) -> RepoResult<Option<Semester>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row =
            sqlx::query_as::<_, (Uuid, Uuid, String, NaiveDate, NaiveDate, serde_json::Value)>(
                "SELECT id, school_id, name, start_date, end_date, teaching_week_config \
             FROM semesters \
             WHERE $1 BETWEEN start_date AND end_date \
             ORDER BY start_date DESC LIMIT 1",
            )
            .bind(date)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(
            |(id, school_id, name, start_date, end_date, teaching_week_config)| Semester {
                id,
                school_id,
                name,
                start_date,
                end_date,
                teaching_week_config,
            },
        ))
    }

    async fn find_by_id(&self, semester_id: Uuid) -> RepoResult<Option<Semester>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row =
            sqlx::query_as::<_, (Uuid, Uuid, String, NaiveDate, NaiveDate, serde_json::Value)>(
                "SELECT id, school_id, name, start_date, end_date, teaching_week_config \
             FROM semesters WHERE id = $1",
            )
            .bind(semester_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(
            |(id, school_id, name, start_date, end_date, teaching_week_config)| Semester {
                id,
                school_id,
                name,
                start_date,
                end_date,
                teaching_week_config,
            },
        ))
    }
}

#[derive(Clone)]
pub struct SqlxSectionTimeRepo {
    pool: Option<PgPool>,
}

impl SqlxSectionTimeRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SectionTimeRepo for SqlxSectionTimeRepo {
    async fn list_by_semester(&self, semester_id: Uuid) -> RepoResult<Vec<SectionTime>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (i32, NaiveTime, NaiveTime)>(
            "SELECT section_no, start_time, end_time FROM section_times \
             WHERE semester_id = $1 ORDER BY section_no",
        )
        .bind(semester_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(section_no, start_time, end_time)| SectionTime {
                section_no,
                start_time,
                end_time,
            })
            .collect())
    }
}

#[derive(Clone)]
pub struct SqlxCourseScheduleRepo {
    pool: Option<PgPool>,
}

impl SqlxCourseScheduleRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CourseScheduleRepo for SqlxCourseScheduleRepo {
    async fn list_by_student_semester(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
        weekdays: &[i16],
    ) -> RepoResult<Vec<CourseSchedule>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, CourseRow>(
            "SELECT id, student_id, semester_id, course_name, teacher, weekday, \
                    start_section, end_section, start_week, end_week, week_type, classroom \
             FROM course_schedules \
             WHERE student_id = $1 AND semester_id = $2 AND weekday = ANY($3) \
             ORDER BY weekday, start_section",
        )
        .bind(student_id)
        .bind(semester_id)
        .bind(weekdays)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            // DB CHECK 已保证取值合法；非法值仍被忽略而非导致 500。
            .filter_map(|row| {
                WeekType::from_str(&row.week_type).map(|week_type| CourseSchedule {
                    id: row.id,
                    student_id: row.student_id,
                    semester_id: row.semester_id,
                    course_name: row.course_name,
                    teacher: row.teacher,
                    weekday: row.weekday,
                    start_section: row.start_section,
                    end_section: row.end_section,
                    start_week: row.start_week,
                    end_week: row.end_week,
                    week_type,
                    classroom: row.classroom,
                })
            })
            .collect())
    }
}

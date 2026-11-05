//! 课表用例编排：当前学期、今日课表、某周课表。
//!
//! 业务规则（教学周 / 单双周 / 节次时间推导）全部委托 `domain::schedule` 的纯函数；
//! 本层只负责取数、按 `student_id` 做隔离过滤与错误映射，不实现 HTTP 细节。

use std::sync::Arc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::ports::{CourseScheduleRepo, RepoError, SectionTimeRepo, SemesterRepo};
use crate::domain::schedule::{
    CourseSchedule, ScheduleError, Semester, WeekType, is_active_in_week, resolve_section_time,
    teaching_week_of, total_weeks_of, week_start_of, weekday_number,
};
use crate::error::{AppError, ErrorCode};

/// 学期引用（响应最小字段）。
#[derive(Debug, Clone)]
pub struct SemesterRef {
    pub id: Uuid,
    pub name: String,
}

/// 教学周配置视图。
#[derive(Debug, Clone)]
pub struct TeachingWeekConfig {
    pub current_week: u32,
    pub total_weeks: u32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

/// 当前学期视图。
#[derive(Debug, Clone)]
pub struct CurrentSemesterView {
    pub semester: SemesterRef,
    pub config: TeachingWeekConfig,
}

/// 已解析时间的课程项（领域视图，非 SQLx 实体）。
#[derive(Debug, Clone)]
pub struct ScheduleCourse {
    pub id: Uuid,
    pub course_name: String,
    pub weekday: i16,
    pub start_section: i32,
    pub end_section: i32,
    pub start_time: String,
    pub end_time: String,
    pub classroom: Option<String>,
    pub teacher: Option<String>,
    pub week_type: WeekType,
}

/// 今日课表视图。
#[derive(Debug, Clone)]
pub struct TodayView {
    pub date: NaiveDate,
    pub teaching_week: u32,
    pub semester: SemesterRef,
    pub courses: Vec<ScheduleCourse>,
}

/// 某周课表视图。
#[derive(Debug, Clone)]
pub struct WeekView {
    pub semester: SemesterRef,
    pub week_start: NaiveDate,
    pub teaching_week: u32,
    pub courses: Vec<ScheduleCourse>,
}

/// 课表查询服务。
pub struct ScheduleService {
    semesters: Arc<dyn SemesterRepo>,
    section_times: Arc<dyn SectionTimeRepo>,
    courses: Arc<dyn CourseScheduleRepo>,
}

impl ScheduleService {
    pub fn new(
        semesters: Arc<dyn SemesterRepo>,
        section_times: Arc<dyn SectionTimeRepo>,
        courses: Arc<dyn CourseScheduleRepo>,
    ) -> Self {
        Self {
            semesters,
            section_times,
            courses,
        }
    }

    /// 当前学期及教学周配置。
    pub async fn current_semester(
        &self,
        today: NaiveDate,
    ) -> Result<CurrentSemesterView, AppError> {
        let semester = self.semester_on(today).await?;
        let current_week = teaching_week_of(&semester, today).map_err(map_schedule_error)?;
        let total_weeks = total_weeks_of(&semester).map_err(map_schedule_error)?;
        Ok(CurrentSemesterView {
            semester: SemesterRef {
                id: semester.id,
                name: semester.name,
            },
            config: TeachingWeekConfig {
                current_week,
                total_weeks,
                start_date: semester.start_date,
                end_date: semester.end_date,
            },
        })
    }

    /// 本人今日（或指定日期）课表。
    pub async fn today_schedule(
        &self,
        student_id: Uuid,
        date: NaiveDate,
        week_type: Option<WeekType>,
    ) -> Result<TodayView, AppError> {
        let semester = self.semester_on(date).await?;
        let teaching_week = teaching_week_of(&semester, date).map_err(map_schedule_error)?;
        let weekdays = [weekday_number(date)];
        let mut courses = self
            .load_courses(student_id, &semester, teaching_week, &weekdays, week_type)
            .await?;
        courses.sort_by_key(|course| (course.weekday, course.start_section));
        Ok(TodayView {
            date,
            teaching_week,
            semester: SemesterRef {
                id: semester.id,
                name: semester.name,
            },
            courses,
        })
    }

    /// 本人某周课表；`semester_id` 缺省取当前学期，`week_start` 缺省取今天所在周的周一。
    pub async fn week_schedule(
        &self,
        student_id: Uuid,
        week_start: Option<NaiveDate>,
        semester_id: Option<Uuid>,
        today: NaiveDate,
        week_type: Option<WeekType>,
    ) -> Result<WeekView, AppError> {
        let semester = match semester_id {
            Some(id) => self
                .semesters
                .find_by_id(id)
                .await
                .map_err(map_repo_error)?
                .ok_or_else(|| {
                    AppError::coded(ErrorCode::ScheduleSemesterNotFound, "学期不存在")
                })?,
            None => self.semester_on(today).await?,
        };
        // 归一为所在周周一：容忍非周一输入，避免教学周推导错位。
        let week_start = week_start_of(week_start.unwrap_or(today));
        let teaching_week = teaching_week_of(&semester, week_start).map_err(map_schedule_error)?;
        let weekdays: Vec<i16> = (1..=7).collect();
        let mut courses = self
            .load_courses(student_id, &semester, teaching_week, &weekdays, week_type)
            .await?;
        courses.sort_by_key(|course| (course.weekday, course.start_section));
        Ok(WeekView {
            semester: SemesterRef {
                id: semester.id,
                name: semester.name,
            },
            week_start,
            teaching_week,
            courses,
        })
    }

    /// 取当前学期；无命中 → 404（领域码 `SCHEDULE_SEMESTER_NOT_FOUND`）。
    async fn semester_on(&self, date: NaiveDate) -> Result<Semester, AppError> {
        self.semesters
            .find_current_on(date)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| {
                AppError::coded(ErrorCode::ScheduleSemesterNotFound, "当前没有可用的学期")
            })
    }

    /// 取本人该学期课程（恒以 `student_id` 过滤），过筛生效周与单双周，再由节次配置推导时间。
    async fn load_courses(
        &self,
        student_id: Uuid,
        semester: &Semester,
        teaching_week: u32,
        weekdays: &[i16],
        week_type: Option<WeekType>,
    ) -> Result<Vec<ScheduleCourse>, AppError> {
        let schedules = self
            .courses
            .list_by_student_semester(student_id, semester.id, weekdays)
            .await
            .map_err(map_repo_error)?;

        let active: Vec<CourseSchedule> = schedules
            .into_iter()
            .filter(|schedule| is_active_in_week(schedule, teaching_week))
            .filter(|schedule| week_type.is_none_or(|expected| schedule.week_type == expected))
            .collect();

        if active.is_empty() {
            // 无生效课程时无需查询节次配置，也避免无谓的"未配置节次"告警。
            return Ok(Vec::new());
        }

        let times = self
            .section_times
            .list_by_semester(semester.id)
            .await
            .map_err(map_repo_error)?;

        active
            .into_iter()
            .map(|schedule| {
                let (start_time, end_time) =
                    resolve_section_time(&times, schedule.start_section, schedule.end_section)
                        .map_err(map_schedule_error)?;
                Ok(ScheduleCourse {
                    id: schedule.id,
                    course_name: schedule.course_name,
                    weekday: schedule.weekday,
                    start_section: schedule.start_section,
                    end_section: schedule.end_section,
                    start_time,
                    end_time,
                    classroom: schedule.classroom,
                    teacher: schedule.teacher,
                    week_type: schedule.week_type,
                })
            })
            .collect()
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 课表读取不期望出现唯一冲突。
        RepoError::Conflict => AppError::internal("服务内部错误"),
        RepoError::NotFound => AppError::not_found("资源不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

fn map_schedule_error(err: ScheduleError) -> AppError {
    let message = err.message();
    match err {
        // 领域细分码：节次未配置 / 学期区间非法（422）、学期不存在（404）。
        ScheduleError::SectionTimeNotConfigured { .. } => {
            AppError::coded(ErrorCode::ScheduleSectionTimeNotConfigured, message)
        }
        ScheduleError::InvalidSemesterRange => {
            AppError::coded(ErrorCode::ScheduleInvalidSemesterRange, message)
        }
        ScheduleError::NoCurrentSemester => {
            AppError::coded(ErrorCode::ScheduleSemesterNotFound, message)
        }
        // 参数类错误沿用通用码（400）。
        ScheduleError::DateOutsideSemester | ScheduleError::InvalidDate(_) => {
            AppError::validation(message)
        }
    }
}

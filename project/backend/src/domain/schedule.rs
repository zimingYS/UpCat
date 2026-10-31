//! 课表领域模型与纯计算规则。
//!
//! 设计取舍（"为什么"）：
//! - 教学周口径：以学期 `start_date` 所在周的**周一**为第 1 周起点（对齐多数高校按自然周排课），
//!   故第 1 周恒为**奇数周**；单双周按 `teaching_week` 的奇偶判定，避免"按自然周计数"与"按学期周计数"错位。
//! - 全部计算为纯函数（不触库、不依赖 axum/sqlx/reqwest），便于单测与跨层复用。
//! - 节次时间一律来自数据库配置（D06）；未配置返回具名错误，禁止 panic 或返回空时间。

use chrono::{Datelike, Duration, NaiveDate, NaiveTime};
use uuid::Uuid;

/// 日期字符串格式（API 契约 §1.1）。
pub const DATE_FORMAT: &str = "%Y-%m-%d";
/// 时间字符串格式（API 契约 §4.4 的 `start_time`/`end_time`）。
pub const TIME_FORMAT: &str = "%H:%M";

/// 单双周类型（受控枚举：仅 `every`/`odd`/`even`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekType {
    Every,
    Odd,
    Even,
}

impl WeekType {
    /// 仅接受契约允许的三值，其余返回 `None`（调用方转 400）。
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "every" => Some(Self::Every),
            "odd" => Some(Self::Odd),
            "even" => Some(Self::Even),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Every => "every",
            Self::Odd => "odd",
            Self::Even => "even",
        }
    }
}

/// 学期。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Semester {
    pub id: Uuid,
    pub school_id: Uuid,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    /// 教学周配置（jsonb）。本轮仅识别可选 `total_weeks` 覆盖，其余保留供后续扩展。
    pub teaching_week_config: serde_json::Value,
}

/// 节次时间配置（来自数据库，D06）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionTime {
    pub section_no: i32,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
}

/// 课程安排（归属用户，不归属班级）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseSchedule {
    pub id: Uuid,
    pub student_id: Uuid,
    pub semester_id: Uuid,
    pub course_name: String,
    pub teacher: Option<String>,
    pub weekday: i16,
    pub start_section: i32,
    pub end_section: i32,
    pub start_week: i32,
    pub end_week: i32,
    pub week_type: WeekType,
    pub classroom: Option<String>,
}

/// 课表领域具名错误（由 `application` 映射为 `AppError`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    /// `YYYY-MM-DD` 解析失败。
    InvalidDate(String),
    /// 无可用当前学期。
    NoCurrentSemester,
    /// 所查日期早于学期起点。
    DateOutsideSemester,
    /// 学期起止日期不合法。
    InvalidSemesterRange,
    /// 节次时间未配置（取不到 `start_time`/`end_time`）。
    SectionTimeNotConfigured { section_no: i32 },
}

impl ScheduleError {
    /// 面向用户的可读消息（不含内部细节/连接串）。
    pub fn message(&self) -> String {
        match self {
            ScheduleError::InvalidDate(value) => {
                format!("日期格式不合法：{value}（应为 YYYY-MM-DD）")
            }
            ScheduleError::NoCurrentSemester => "当前没有可用的学期".to_string(),
            ScheduleError::DateOutsideSemester => "所查日期不在学期范围内".to_string(),
            ScheduleError::InvalidSemesterRange => "学期起止日期配置不合法".to_string(),
            ScheduleError::SectionTimeNotConfigured { section_no } => {
                format!("第 {section_no} 节的节次时间未配置")
            }
        }
    }
}

/// 解析 `YYYY-MM-DD`；严格按该格式，非法返回 `InvalidDate`。
pub fn parse_iso_date(raw: &str) -> Result<NaiveDate, ScheduleError> {
    NaiveDate::parse_from_str(raw.trim(), DATE_FORMAT)
        .map_err(|_| ScheduleError::InvalidDate(raw.trim().to_string()))
}

/// 格式化时间为 `HH:mm`。
pub fn format_time(value: NaiveTime) -> String {
    value.format(TIME_FORMAT).to_string()
}

/// 返回日期所在周的周一（ISO 周起点）；跨月/跨年由日期算术保证。
pub fn week_start_of(date: NaiveDate) -> NaiveDate {
    let offset = date.weekday().num_days_from_monday() as i64;
    date - Duration::days(offset)
}

/// ISO 星期序号：1=周一 … 7=周日。
pub fn weekday_number(date: NaiveDate) -> i16 {
    date.weekday().num_days_from_monday() as i16 + 1
}

/// 教学周：以 `start_date` 所在周的周一为第 1 周起点。
pub fn teaching_week_of(semester: &Semester, date: NaiveDate) -> Result<u32, ScheduleError> {
    if semester.end_date < semester.start_date {
        return Err(ScheduleError::InvalidSemesterRange);
    }
    let first_monday = week_start_of(semester.start_date);
    let days = (date - first_monday).num_days();
    if days < 0 {
        return Err(ScheduleError::DateOutsideSemester);
    }
    Ok((days / 7) as u32 + 1)
}

/// 教学总周数：优先取 `teaching_week_config.total_weeks` 覆盖，否则按起止日期推导。
pub fn total_weeks_of(semester: &Semester) -> Result<u32, ScheduleError> {
    if let Some(weeks) = semester
        .teaching_week_config
        .get("total_weeks")
        .and_then(|value| value.as_u64())
    {
        if weeks > 0 {
            return Ok(weeks as u32);
        }
    }
    if semester.end_date < semester.start_date {
        return Err(ScheduleError::InvalidSemesterRange);
    }
    let first_monday = week_start_of(semester.start_date);
    let days = (semester.end_date - first_monday).num_days();
    if days < 0 {
        return Err(ScheduleError::InvalidSemesterRange);
    }
    Ok((days / 7) as u32 + 1)
}

/// 单双周匹配：第 1 周视为奇数周。
pub fn matches_week_type(week_type: WeekType, teaching_week: u32) -> bool {
    match week_type {
        WeekType::Every => true,
        WeekType::Odd => teaching_week % 2 == 1,
        WeekType::Even => teaching_week % 2 == 0,
    }
}

/// 课程在某教学周是否生效：既要在起止周区间内，又要满足单双周。
pub fn is_active_in_week(schedule: &CourseSchedule, teaching_week: u32) -> bool {
    let week = teaching_week as i32;
    week >= schedule.start_week
        && week <= schedule.end_week
        && matches_week_type(schedule.week_type, teaching_week)
}

/// 由节次配置推导某段课程的起止时间（`start_section` 的 `start_time` + `end_section` 的 `end_time`）。
///
/// 任一端未配置即返回 `SectionTimeNotConfigured`——不使用写死时间、不返回空串。
pub fn resolve_section_time(
    times: &[SectionTime],
    start_section: i32,
    end_section: i32,
) -> Result<(String, String), ScheduleError> {
    let start = times
        .iter()
        .find(|item| item.section_no == start_section)
        .ok_or(ScheduleError::SectionTimeNotConfigured {
            section_no: start_section,
        })?;
    let end = times
        .iter()
        .find(|item| item.section_no == end_section)
        .ok_or(ScheduleError::SectionTimeNotConfigured {
            section_no: end_section,
        })?;
    Ok((format_time(start.start_time), format_time(end.end_time)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(raw: &str) -> NaiveDate {
        NaiveDate::parse_from_str(raw, DATE_FORMAT).expect("valid test date")
    }

    fn time(hour: u32, minute: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, minute, 0).expect("valid test time")
    }

    fn make_semester(start: &str, end: &str) -> Semester {
        Semester {
            id: Uuid::new_v4(),
            school_id: Uuid::new_v4(),
            name: "2026-2027 学年第一学期".to_string(),
            start_date: date(start),
            end_date: date(end),
            teaching_week_config: serde_json::json!({}),
        }
    }

    fn course(week_type: WeekType, start_week: i32, end_week: i32) -> CourseSchedule {
        CourseSchedule {
            id: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
            course_name: "数据结构".to_string(),
            teacher: Some("张老师".to_string()),
            weekday: 1,
            start_section: 1,
            end_section: 2,
            start_week,
            end_week,
            week_type,
            classroom: Some("教学楼 A101".to_string()),
        }
    }

    #[test]
    fn week_start_normalises_to_monday() {
        // 2026-10-29 是周四 -> 所在周周一为 2026-10-26。
        assert_eq!(week_start_of(date("2026-10-29")), date("2026-10-26"));
        // 周一自身不变。
        assert_eq!(week_start_of(date("2026-10-26")), date("2026-10-26"));
        // 周日归属当周（其周一为前一日）。
        assert_eq!(week_start_of(date("2026-11-01")), date("2026-10-26"));
    }

    #[test]
    fn teaching_week_first_week_is_one() {
        let semester = make_semester("2026-09-01", "2027-01-15");
        // 2026-08-31 是周一（学期首周起点），2026-09-01 落第 1 周。
        assert_eq!(teaching_week_of(&semester, date("2026-09-01")).unwrap(), 1);
        assert_eq!(teaching_week_of(&semester, date("2026-08-31")).unwrap(), 1);
        assert_eq!(teaching_week_of(&semester, date("2026-09-07")).unwrap(), 2);
        assert_eq!(teaching_week_of(&semester, date("2026-09-14")).unwrap(), 3);
    }

    #[test]
    fn teaching_week_handles_month_boundary() {
        let semester = make_semester("2026-08-31", "2027-01-15");
        // 2026-09-30 距首周周一 30 天 -> 第 5 周。
        assert_eq!(teaching_week_of(&semester, date("2026-09-30")).unwrap(), 5);
        // 2026-10-01 距首周周一 31 天 -> 第 5 周（不跨周错位）。
        assert_eq!(teaching_week_of(&semester, date("2026-10-01")).unwrap(), 5);
    }

    #[test]
    fn teaching_week_handles_year_boundary() {
        let semester = make_semester("2026-12-21", "2027-01-31");
        assert_eq!(teaching_week_of(&semester, date("2026-12-21")).unwrap(), 1);
        assert_eq!(teaching_week_of(&semester, date("2027-01-04")).unwrap(), 3);
    }

    #[test]
    fn teaching_week_rejects_date_before_semester_and_invalid_range() {
        let semester = make_semester("2026-09-01", "2027-01-15");
        assert!(matches!(
            teaching_week_of(&semester, date("2026-01-01")),
            Err(ScheduleError::DateOutsideSemester)
        ));

        let broken = make_semester("2026-09-01", "2026-08-01");
        assert!(matches!(
            teaching_week_of(&broken, date("2026-09-02")),
            Err(ScheduleError::InvalidSemesterRange)
        ));
    }

    #[test]
    fn matches_week_type_covers_every_odd_even() {
        assert!(matches_week_type(WeekType::Every, 5));
        assert!(matches_week_type(WeekType::Odd, 1));
        assert!(matches_week_type(WeekType::Odd, 3));
        assert!(!matches_week_type(WeekType::Odd, 2));
        assert!(matches_week_type(WeekType::Even, 2));
        assert!(matches_week_type(WeekType::Even, 8));
        assert!(!matches_week_type(WeekType::Even, 1));
    }

    #[test]
    fn is_active_in_week_respects_range_and_parity() {
        let odd = course(WeekType::Odd, 1, 16);
        assert!(is_active_in_week(&odd, 1));
        assert!(is_active_in_week(&odd, 15));
        assert!(!is_active_in_week(&odd, 4)); // 偶数周不生效
        assert!(!is_active_in_week(&odd, 17)); // 超出起止周

        let even = course(WeekType::Even, 2, 16);
        assert!(is_active_in_week(&even, 2));
        assert!(!is_active_in_week(&even, 3));
    }

    #[test]
    fn parse_iso_date_accepts_only_strict_format() {
        assert_eq!(parse_iso_date("2026-10-26").unwrap(), date("2026-10-26"));
        assert!(matches!(
            parse_iso_date("2026-13-99"),
            Err(ScheduleError::InvalidDate(_))
        ));
        assert!(matches!(
            parse_iso_date("not-a-date"),
            Err(ScheduleError::InvalidDate(_))
        ));
        assert!(matches!(
            parse_iso_date("2026/10/26"),
            Err(ScheduleError::InvalidDate(_))
        ));
    }

    #[test]
    fn resolve_section_time_derives_from_config_and_reports_missing() {
        let times = vec![
            SectionTime {
                section_no: 1,
                start_time: time(8, 0),
                end_time: time(8, 45),
            },
            SectionTime {
                section_no: 2,
                start_time: time(8, 55),
                end_time: time(9, 40),
            },
        ];
        let (start, end) = resolve_section_time(&times, 1, 2).unwrap();
        assert_eq!(start, "08:00");
        assert_eq!(end, "09:40");

        assert_eq!(
            resolve_section_time(&times, 3, 4),
            Err(ScheduleError::SectionTimeNotConfigured { section_no: 3 })
        );
    }

    #[test]
    fn total_weeks_prefers_config_override_then_derives() {
        let derived = make_semester("2026-08-31", "2026-09-28");
        // 2026-08-31 为周一；至 2026-09-27 共 27 天 -> 第 5 周。
        assert_eq!(total_weeks_of(&derived).unwrap(), 5);

        let mut overridden = make_semester("2026-08-31", "2026-09-28");
        overridden.teaching_week_config = serde_json::json!({ "total_weeks": 20 });
        assert_eq!(total_weeks_of(&overridden).unwrap(), 20);
    }

    #[test]
    fn week_type_from_str_is_controlled() {
        assert_eq!(WeekType::from_str("every"), Some(WeekType::Every));
        assert_eq!(WeekType::from_str("odd"), Some(WeekType::Odd));
        assert_eq!(WeekType::from_str("even"), Some(WeekType::Even));
        assert_eq!(WeekType::from_str("weekly"), None);
        assert_eq!(WeekType::from_str("monthly"), None);
        assert_eq!(WeekType::Every.as_str(), "every");
    }
}

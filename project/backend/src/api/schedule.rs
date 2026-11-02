//! 课表查询 API：`/semesters/current`、`/schedule/today`、`/schedule/week`。
//!
//! 薄 Handler：只做参数解析/校验、调用用例与 DTO 转换；业务计算在 `application`/`domain`。
//! 身份一律取自认证上下文（`AuthContext`），**不读取**任何 `student_id`/`user_id` 参数。

use axum::Json;
use axum::extract::{Extension, Query, Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::{Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::auth_middleware::AuthContext;
use crate::application::schedule::{
    CurrentSemesterView, ScheduleCourse, SemesterRef, TodayView, WeekView,
};
use crate::domain::schedule::{WeekType, parse_iso_date};
use crate::error::{ApiError, ApiResponse, AppError, RequestId};
use crate::state::AppState;

/// 校园本地"今天"：固定 +08:00（Asia/Shanghai 无夏令时）。
///
/// 学校时区来源（`schools.timezone`）属待确认项（设计 S11）；以固定偏移保证"今日/本周"稳定。
pub(crate) fn today_local() -> NaiveDate {
    (Utc::now() + Duration::hours(8)).date_naive()
}

#[derive(Debug, Deserialize)]
pub struct TodayQuery {
    pub date: Option<String>,
    pub week_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WeekQuery {
    pub week_start: Option<String>,
    pub semester_id: Option<String>,
    pub week_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SemesterRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CourseItemDto {
    pub id: Uuid,
    pub course_name: String,
    pub weekday: i16,
    pub start_section: i32,
    pub end_section: i32,
    pub start_time: String,
    pub end_time: String,
    pub classroom: Option<String>,
    pub teacher: Option<String>,
    pub week_type: &'static str,
}

#[derive(Debug, Serialize)]
pub struct WeekDataDto {
    pub semester: SemesterRefDto,
    pub week_start: NaiveDate,
    pub teaching_week: u32,
    pub courses: Vec<CourseItemDto>,
}

#[derive(Debug, Serialize)]
pub struct TodayDataDto {
    pub date: NaiveDate,
    pub teaching_week: u32,
    pub semester: SemesterRefDto,
    pub courses: Vec<CourseItemDto>,
}

#[derive(Debug, Serialize)]
pub struct TeachingWeekConfigDto {
    pub current_week: u32,
    pub total_weeks: u32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[derive(Debug, Serialize)]
pub struct CurrentSemesterDataDto {
    pub semester: SemesterRefDto,
    pub teaching_week_config: TeachingWeekConfigDto,
}

/// 解析并校验 `week_type`；仅 `every`/`odd`/`even`，非法 → 400。
fn parse_week_type(
    raw: Option<&str>,
    request_id: &RequestId,
) -> Result<Option<WeekType>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => WeekType::from_str(value).map(Some).ok_or_else(|| {
            AppError::validation("week_type 仅允许 every/odd/even").into_api(request_id.clone())
        }),
    }
}

fn parse_date_param(
    raw: Option<&str>,
    request_id: &RequestId,
) -> Result<Option<NaiveDate>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => parse_iso_date(value)
            .map(Some)
            .map_err(|err| AppError::validation(err.message()).into_api(request_id.clone())),
    }
}

fn parse_uuid_param(raw: Option<&str>, request_id: &RequestId) -> Result<Option<Uuid>, ApiError> {
    match raw {
        None => Ok(None),
        Some(value) => Uuid::parse_str(value.trim()).map(Some).map_err(|_| {
            AppError::validation("semester_id 必须是合法的 UUID").into_api(request_id.clone())
        }),
    }
}

/// 查询串级校验：供前置中间件复用，使非法参数在**鉴权前**即返回 400。
pub fn validate_query(query: Option<&str>) -> Result<(), AppError> {
    let Some(query) = query else {
        return Ok(());
    };
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "date" | "week_start" => {
                parse_iso_date(value).map_err(|err| AppError::validation(err.message()))?;
            }
            "semester_id" => {
                Uuid::parse_str(value.trim())
                    .map_err(|_| AppError::validation("semester_id 必须是合法的 UUID"))?;
            }
            "week_type" => {
                if WeekType::from_str(value).is_none() {
                    return Err(AppError::validation("week_type 仅允许 every/odd/even"));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// 课表路由前置校验中间件：非法查询参数在**鉴权前**返回 400（fail fast，避免无谓数据库访问）。
pub async fn validate_schedule_query(request: Request, next: Next) -> Response {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_else(RequestId::generate);
    match validate_query(request.uri().query()) {
        Ok(()) => next.run(request).await,
        Err(err) => err.into_api(request_id).into_response(),
    }
}

/// `GET /api/v1/semesters/current`
pub async fn current_semester(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    _context: AuthContext,
) -> Result<Json<ApiResponse<CurrentSemesterDataDto>>, ApiError> {
    let view = match state.schedule.current_semester(today_local()).await {
        Ok(view) => view,
        Err(err) => return Err(err.into_api(request_id)),
    };
    Ok(Json(ApiResponse::ok(
        to_current_semester_dto(view),
        &request_id,
        "请求成功",
    )))
}

/// `GET /api/v1/schedule/today`
pub async fn today(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<TodayQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<TodayDataDto>>, ApiError> {
    let date = parse_date_param(query.date.as_deref(), &request_id)?.unwrap_or_else(today_local);
    let week_type = parse_week_type(query.week_type.as_deref(), &request_id)?;
    match state
        .schedule
        .today_schedule(context.user.user_id, date, week_type)
        .await
    {
        Ok(view) => Ok(Json(ApiResponse::ok(
            to_today_dto(view),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

/// `GET /api/v1/schedule/week`
pub async fn week(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<WeekQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<WeekDataDto>>, ApiError> {
    let week_start = parse_date_param(query.week_start.as_deref(), &request_id)?;
    let semester_id = parse_uuid_param(query.semester_id.as_deref(), &request_id)?;
    let week_type = parse_week_type(query.week_type.as_deref(), &request_id)?;
    match state
        .schedule
        .week_schedule(
            context.user.user_id,
            week_start,
            semester_id,
            today_local(),
            week_type,
        )
        .await
    {
        Ok(view) => Ok(Json(ApiResponse::ok(
            to_week_dto(view),
            &request_id,
            "请求成功",
        ))),
        Err(err) => Err(err.into_api(request_id)),
    }
}

fn to_semester_ref(view: SemesterRef) -> SemesterRefDto {
    SemesterRefDto {
        id: view.id,
        name: view.name,
    }
}

pub(crate) fn to_course_item(course: ScheduleCourse) -> CourseItemDto {
    CourseItemDto {
        id: course.id,
        course_name: course.course_name,
        weekday: course.weekday,
        start_section: course.start_section,
        end_section: course.end_section,
        start_time: course.start_time,
        end_time: course.end_time,
        classroom: course.classroom,
        teacher: course.teacher,
        week_type: course.week_type.as_str(),
    }
}

fn to_today_dto(view: TodayView) -> TodayDataDto {
    TodayDataDto {
        date: view.date,
        teaching_week: view.teaching_week,
        semester: to_semester_ref(view.semester),
        courses: view.courses.into_iter().map(to_course_item).collect(),
    }
}

fn to_week_dto(view: WeekView) -> WeekDataDto {
    WeekDataDto {
        semester: to_semester_ref(view.semester),
        week_start: view.week_start,
        teaching_week: view.teaching_week,
        courses: view.courses.into_iter().map(to_course_item).collect(),
    }
}

fn to_current_semester_dto(view: CurrentSemesterView) -> CurrentSemesterDataDto {
    CurrentSemesterDataDto {
        semester: to_semester_ref(view.semester),
        teaching_week_config: TeachingWeekConfigDto {
            current_week: view.config.current_week,
            total_weeks: view.config.total_weeks,
            start_date: view.config.start_date,
            end_date: view.config.end_date,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn invalid_week_type_maps_to_400() {
        let err = validate_query(Some("week_type=monthly")).unwrap_err();
        assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);
        assert_eq!(err.error_code(), crate::error::ErrorCode::ValidationError);
    }

    #[test]
    fn invalid_query_params_map_to_400() {
        for query in [
            "date=2026-13-99",
            "week_start=abc",
            "semester_id=not-a-uuid",
        ] {
            let err = validate_query(Some(query)).unwrap_err();
            assert_eq!(err.status_code(), StatusCode::BAD_REQUEST, "query={query}");
        }
    }

    #[test]
    fn valid_query_passes() {
        assert!(
            validate_query(Some(
                "week_start=2026-10-26&semester_id=8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11&week_type=odd"
            ))
            .is_ok()
        );
        assert!(validate_query(None).is_ok());
        assert!(validate_query(Some("unknown=whatever")).is_ok());
    }

    #[test]
    fn parse_helpers_accept_valid_values() {
        let request_id = RequestId::generate();
        assert!(
            parse_date_param(Some("2026-10-26"), &request_id)
                .unwrap()
                .is_some()
        );
        assert!(
            parse_uuid_param(Some("8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"), &request_id)
                .unwrap()
                .is_some()
        );
        assert_eq!(
            parse_week_type(Some("odd"), &request_id).unwrap(),
            Some(WeekType::Odd)
        );
    }
}

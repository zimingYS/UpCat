//! AI 个人上下文工具（`docs/AI泛化能力设计.md` §10.4 L2 层，Wave A）。
//!
//! 两个工具共享一条铁律：**`user_id` 只来自 `X-Context-Token`**，body 里的
//! 任何用户标识一律忽略——这是行级鉴权的唯一入口。
//!
//! - `profile_context`：年级/专业/班级/GPA/目标方向/技能标签 → 让回答自动个性化；
//! - `job_match`：按"学生技能标签 × 职位要求技能"打分 → 岗位推荐带匹配分与命中/待补技能。
//!
//! 打分口径刻意做成可解释的线性公式（业务层算分、AI 只负责解释），
//! 避免"AI 说了算"：命中率越高分越高，命中技能与待补技能都回传，模型据此组织语言。

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

/// 学生画像（AI 上下文用；字段缺省即为未填写，不做兜底编造）。
#[derive(Debug, Clone, Default, Serialize)]
pub struct ProfileContext {
    pub display_name: String,
    pub student_no: Option<String>,
    pub college: Option<String>,
    pub major: Option<String>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub gpa: Option<f64>,
    pub goal_direction: Option<String>,
    pub skills: Vec<String>,
}

/// 岗位匹配命中（一条 = 一张引用卡）。
#[derive(Debug, Clone, Serialize)]
pub struct JobMatchHit {
    pub job_id: String,
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub salary: Option<String>,
    pub degree_required: Option<String>,
    pub deadline: Option<String>,
    pub match_score: i32,
    pub hit_skills: Vec<String>,
    pub missing_skills: Vec<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct ProfileRow {
    display_name: Option<String>,
    student_no: Option<String>,
    college: Option<String>,
    major: Option<String>,
    grade: Option<String>,
    class_name: Option<String>,
    gpa: Option<f64>,
    goal_direction: Option<String>,
    skill_names: Vec<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct JobRow {
    id: Uuid,
    title: String,
    company: String,
    location: Option<String>,
    salary_min: Option<i32>,
    salary_max: Option<i32>,
    degree_required: Option<String>,
    skills: Vec<String>,
    deadline: Option<String>,
    description: String,
}

/// 个人上下文工具集。
pub struct AiToolService {
    db: Option<PgPool>,
}

impl AiToolService {
    pub fn new(db: Option<PgPool>) -> Self {
        Self { db }
    }

    fn pool(&self) -> Result<&PgPool, AppError> {
        self.db
            .as_ref()
            .ok_or_else(|| AppError::service_unavailable("数据库未就绪，个人上下文工具不可用"))
    }

    /// 读取学生画像；非学生或未建档案时返回 `None`（工具层回空 hits，不报错）。
    pub async fn profile_context(&self, uid: Uuid) -> Result<Option<ProfileContext>, AppError> {
        let row = sqlx::query_as::<_, ProfileRow>(
            r#"
            SELECT u.display_name,
                   sp.student_no,
                   sp.college,
                   sp.major,
                   sp.grade,
                   sp.class_name,
                   sp.gpa::float8 AS gpa,
                   sp.goal_direction,
                   COALESCE(
                       (SELECT array_agg(t.name ORDER BY t.sort)
                          FROM tags t
                         WHERE t.kind = 'skill'
                           AND t.slug = ANY(COALESCE(sp.skill_tags, '{}'))),
                       '{}'
                   ) AS skill_names
              FROM users u
              LEFT JOIN student_profiles sp ON sp.user_id = u.id
             WHERE u.id = $1
            "#,
        )
        .bind(uid)
        .fetch_optional(self.pool()?)
        .await
        .map_err(|err| AppError::internal(format!("读取学生画像失败：{err}")))?;

        Ok(row.map(|row| {
            let skills = dedupe_skills(&row.skill_names);
            ProfileContext {
                display_name: row.display_name.unwrap_or_default(),
                student_no: row.student_no,
                college: row.college,
                major: row.major,
                grade: row.grade,
                class_name: row.class_name,
                gpa: row.gpa,
                goal_direction: row.goal_direction,
                skills,
            }
        }))
    }

    /// 岗位匹配：以学生技能标签为基准给在招职位打分，返回按分排序的前 N 条。
    ///
    /// 一次扫描最多 80 条在招职位（技能命中率排序在内存完成，SQL 保持简单可读）。
    pub async fn job_match(
        &self,
        uid: Uuid,
        query: Option<&str>,
        limit: usize,
    ) -> Result<Vec<JobMatchHit>, AppError> {
        let profile = self.profile_context(uid).await?;
        let goal = profile.as_ref().and_then(|p| p.goal_direction.clone());
        let skills = profile.map(|p| p.skills).unwrap_or_default();

        let rows = sqlx::query_as::<_, JobRow>(
            r#"
            SELECT id, title, company, location, salary_min, salary_max,
                   degree_required, skills, deadline::text AS deadline,
                   description
              FROM jobs
             WHERE status = 'published'
               AND (deadline IS NULL OR deadline >= CURRENT_DATE)
             ORDER BY published_at DESC NULLS LAST
             LIMIT 80
            "#,
        )
        .fetch_all(self.pool()?)
        .await
        .map_err(|err| AppError::internal(format!("读取在招职位失败：{err}")))?;

        let hint = query.unwrap_or("").trim().to_lowercase();
        let mut hits: Vec<JobMatchHit> = rows
            .into_iter()
            .map(|row| {
                let (hit_skills, missing_skills) = split_skills(&skills, &row.skills);
                let mut score = score_for(row.skills.len(), hit_skills.len());
                // 目标方向/提问关键词与职位文本相关时给小幅加权（不改变技能主导地位）
                if !hint.is_empty() {
                    let haystack =
                        format!("{} {} {}", row.title, row.company, row.description).to_lowercase();
                    if keyword_overlap(&hint, &haystack) > 0 {
                        score = (score + 4).min(99);
                    }
                }
                if let Some(goal) = goal.as_deref()
                    && !goal.is_empty()
                    && row.description.contains(goal)
                {
                    score = (score + 3).min(99);
                }
                JobMatchHit {
                    job_id: row.id.to_string(),
                    title: row.title,
                    company: row.company,
                    location: row.location,
                    salary: salary_text(row.salary_min, row.salary_max),
                    degree_required: row.degree_required,
                    deadline: row.deadline,
                    match_score: score,
                    hit_skills,
                    missing_skills,
                }
            })
            .collect();

        hits.sort_by(|a, b| {
            b.match_score
                .cmp(&a.match_score)
                .then_with(|| b.hit_skills.len().cmp(&a.hit_skills.len()))
        });
        hits.truncate(limit.clamp(1, 10));
        Ok(hits)
    }
}

/// 技能名去空、去重（标签字典可能含空串）。
fn dedupe_skills(names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in names {
        let name = name.trim().to_string();
        if !name.is_empty() && !out.iter().any(|item| item.eq_ignore_ascii_case(&name)) {
            out.push(name);
        }
    }
    out
}

/// 技能命中：学生技能与职位要求做大小写无关的包含匹配（"Spring" ≈ "Spring Boot"）。
fn split_skills(student: &[String], required: &[String]) -> (Vec<String>, Vec<String>) {
    let mut hit = Vec::new();
    let mut missing = Vec::new();
    for skill in required {
        let skill = skill.trim();
        if skill.is_empty() {
            continue;
        }
        let matched = student.iter().any(|own| {
            let own = own.trim().to_lowercase();
            let want = skill.to_lowercase();
            !own.is_empty() && (own == want || own.contains(&want) || want.contains(&own))
        });
        if matched {
            hit.push(skill.to_string());
        } else {
            missing.push(skill.to_string());
        }
    }
    (hit, missing)
}

/// 匹配分：30 起步，技能命中率占 65 分权重；职位无技能要求时给 45（信息不足不高估）。
fn score_for(required: usize, hits: usize) -> i32 {
    if required == 0 {
        return 45;
    }
    let ratio = hits as f64 / required as f64;
    (30.0 + 65.0 * ratio).round().clamp(30.0, 95.0) as i32
}

/// 提问关键词与职位文本的粗匹配：取提问里的二元片段，命中任意一个即算相关。
fn keyword_overlap(hint: &str, haystack: &str) -> usize {
    let chars: Vec<char> = hint.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.len() < 2 {
        return 0;
    }
    let mut hits = 0;
    for pair in chars.windows(2).take(12) {
        let token: String = pair.iter().collect();
        if haystack.contains(&token) {
            hits += 1;
        }
    }
    hits
}

fn salary_text(min: Option<i32>, max: Option<i32>) -> Option<String> {
    match (min, max) {
        (Some(min), Some(max)) => Some(format!("{min}-{max}K")),
        (Some(min), None) => Some(format!("{min}K 起")),
        (None, Some(max)) => Some(format!("{max}K 以内")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{keyword_overlap, salary_text, score_for, split_skills};

    #[test]
    fn split_skills_is_case_insensitive_and_fuzzy() {
        let student = vec!["Java".to_string(), "Spring Boot".to_string()];
        let required = vec![
            "java".to_string(),
            "Spring".to_string(),
            "Redis".to_string(),
        ];
        let (hit, missing) = split_skills(&student, &required);
        assert_eq!(hit, vec!["java".to_string(), "Spring".to_string()]);
        assert_eq!(missing, vec!["Redis".to_string()]);
    }

    #[test]
    fn score_grows_with_hit_ratio() {
        assert_eq!(score_for(0, 0), 45);
        assert!(score_for(4, 1) < score_for(4, 3));
        assert_eq!(score_for(4, 4), 95);
    }

    #[test]
    fn salary_formats_all_shapes() {
        assert_eq!(salary_text(Some(20), Some(40)).unwrap(), "20-40K");
        assert_eq!(salary_text(Some(20), None).unwrap(), "20K 起");
        assert_eq!(salary_text(None, Some(40)).unwrap(), "40K 以内");
        assert!(salary_text(None, None).is_none());
    }

    #[test]
    fn keyword_overlap_detects_related_text() {
        assert!(keyword_overlap("后端岗位推荐", "java后端开发工程师") > 0);
        assert_eq!(keyword_overlap("后端岗位", "产品经理"), 0);
    }
}

//! 岗位技能匹配打分（纯函数，业务层口径）。
//!
//! AI 工具（`application::ai_tools`）与投递快照（seed / `job_flow_repo`）共用同一套
//! 打分逻辑，保证「实时推荐分」与「投递时快照分」口径一致、可解释：
//! 命中率越高分越高，命中技能与待补技能都回传。

use serde::Serialize;

/// 投递时的匹配快照（写入 `applications.match_snapshot`）。
#[derive(Debug, Clone, Serialize)]
pub struct MatchSnapshot {
    pub score: i32,
    pub hit_skills: Vec<String>,
    pub missing_skills: Vec<String>,
}

/// 技能命中：学生技能与职位要求做大小写无关的包含匹配（"Spring" ≈ "Spring Boot"）。
pub fn split_skills(student: &[String], required: &[String]) -> (Vec<String>, Vec<String>) {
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
pub fn score_for(required: usize, hits: usize) -> i32 {
    if required == 0 {
        return 45;
    }
    let ratio = hits as f64 / required as f64;
    (30.0 + 65.0 * ratio).round().clamp(30.0, 95.0) as i32
}

/// 一次匹配计算：技能拆分 + 打分，产出可直接落库的快照。
pub fn match_snapshot(student: &[String], required: &[String]) -> MatchSnapshot {
    let (hit_skills, missing_skills) = split_skills(student, required);
    let score = score_for(required.len(), hit_skills.len());
    MatchSnapshot {
        score,
        hit_skills,
        missing_skills,
    }
}

#[cfg(test)]
mod tests {
    use super::{match_snapshot, score_for, split_skills};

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
    fn snapshot_carries_score_and_skill_split() {
        let snap = match_snapshot(
            &["Java".to_string()],
            &["java".to_string(), "K8s".to_string()],
        );
        assert_eq!(snap.score, score_for(2, 1));
        assert_eq!(snap.hit_skills, vec!["java".to_string()]);
        assert_eq!(snap.missing_skills, vec!["K8s".to_string()]);
    }

    #[test]
    fn snapshot_without_requirements_gives_neutral_score() {
        let snap = match_snapshot(&["Java".to_string()], &[]);
        assert_eq!(snap.score, 45);
        assert!(snap.hit_skills.is_empty() && snap.missing_skills.is_empty());
    }
}

//! 首页候选问题推荐：LLM 个性化生成 + 模板池兜底。
//!
//! 设计取舍（与 docs/AI泛化能力设计.md §10 呼应）：
//! - **缓存 3 分钟 +「换一批」强制刷新**：兼顾"每次进来不一样"与模型成本；
//! - **失败永不阻塞空态页**：模型故障/未配置时回落本地模板池（同样随机、可个性化）；
//! - 推荐是锦上添花：任何一步失败都返回可用结果，不向上抛错。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::json;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::domain::chat::ChatRepo;
use crate::domain::user::Profile;
use crate::infrastructure::ai_service::AiServiceClient;

/// 进程内缓存时长：空态页反复进出不重复调用模型。
const CACHE_TTL: Duration = Duration::from_secs(180);
/// 每次返回的候选条数：4 张卡片 + 4 个胶囊。
const ITEM_COUNT: usize = 8;
/// 取多少条历史提问给模型做"避重"参考。
const HISTORY_LIMIT: i64 = 8;

/// 兜底模板池：`{major}` 会被用户专业（缺省"计算机"）替换。
const FALLBACK_POOL: &[&str] = &[
    "帮我分析能冲哪些 211 院校的{major}专业",
    "{major} 专业考研院校推荐与分数线对比",
    "帮我看看我适合投哪些在招岗位",
    "{major} 方向秋招有哪些值得投的岗位",
    "2026 年考研报名有什么新政策",
    "今年春招时间线与关键节点梳理",
    "帮我制定一份考研复习规划",
    "结合我的技能标签给出求职补强计划",
    "霍兰德测评结果怎么选专业方向",
    "保研和考研可以同时准备吗，怎么安排",
    "我的简历和目标岗位差哪些技能",
    "留学申请时间线与语言成绩怎么规划",
    "初试倒计时 90 天应该怎么安排冲刺",
    "国考和校招怎么平衡准备时间",
    "考研预报名和正式报名有什么区别",
    "面试前如何准备项目介绍与复盘",
    "{major} 就业前景与对口岗位盘点",
    "推免材料清单和提交时间节点提醒",
];

/// 候选问题推荐服务。
pub struct SuggestionService {
    chat: Arc<dyn ChatRepo>,
    ai: Arc<AiServiceClient>,
    /// 按用户缓存：`uid -> (写入时刻, 候选列表)`。
    cache: Mutex<HashMap<Uuid, (Instant, Vec<String>)>>,
}

impl SuggestionService {
    pub fn new(chat: Arc<dyn ChatRepo>, ai: Arc<AiServiceClient>) -> Self {
        Self {
            chat,
            ai,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// 取该用户的候选问题：命中缓存直接返回，否则尝试 LLM 生成，失败回落模板池。
    ///
    /// `refresh=true`（前端「换一批」）跳过缓存并强制重新生成。
    pub async fn suggest(
        &self,
        user_id: Uuid,
        profile: Option<&Profile>,
        refresh: bool,
    ) -> Vec<String> {
        if !refresh {
            let guard = self.cache.lock().await;
            if let Some((at, items)) = guard.get(&user_id)
                && at.elapsed() < CACHE_TTL
                && !items.is_empty()
            {
                return items.clone();
            }
        }

        let items = match self.generate_from_llm(user_id, profile).await {
            Some(items) if items.len() >= 4 => items,
            _ => fallback_items(profile, ITEM_COUNT),
        };

        {
            let mut guard = self.cache.lock().await;
            guard.insert(user_id, (Instant::now(), items.clone()));
            // 简单的容量保护：超过 500 个用户时清掉过期项，避免进程内存无界增长
            if guard.len() > 500 {
                guard.retain(|_, (at, _)| at.elapsed() < CACHE_TTL);
            }
        }
        items
    }

    /// 调 ai-service 生成；任何异常（未配置/超时/格式不符）都返回 `None`。
    async fn generate_from_llm(
        &self,
        user_id: Uuid,
        profile: Option<&Profile>,
    ) -> Option<Vec<String>> {
        let recent = self
            .chat
            .recent_questions(user_id, HISTORY_LIMIT)
            .await
            .ok()?;
        let payload = json!({
            "profile": profile_map(profile),
            "recent_questions": recent,
            "count": ITEM_COUNT,
        });
        let value = self.ai.generate_suggestions(&payload).await.ok()?;
        let items: Vec<String> = value
            .get("items")?
            .as_array()?
            .iter()
            .filter_map(|item| item.as_str())
            .map(|item| item.trim().chars().take(60).collect::<String>())
            .filter(|item| !item.is_empty())
            .take(ITEM_COUNT)
            .collect();
        if items.len() < 4 {
            return None;
        }
        Some(items)
    }
}

/// 画像 → 模型可读的扁平结构（只给能提升相关性的字段，不发学号/姓名等身份信息）。
fn profile_map(profile: Option<&Profile>) -> serde_json::Value {
    let Some(profile) = profile else {
        return json!({});
    };
    let skills: Vec<&str> = profile
        .skill_tags
        .iter()
        .take(8)
        .map(String::as_str)
        .collect();
    json!({
        "major": profile.major,
        "grade": profile.grade,
        "goal_direction": profile.goal_direction,
        "skills": skills,
    })
}

/// 模板池兜底：按专业替换占位符，并按纳秒时间戳做一次轮转抽样（保证每次不同）。
fn fallback_items(profile: Option<&Profile>, count: usize) -> Vec<String> {
    let major = profile
        .and_then(|item| item.major.clone())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "计算机".to_string());
    // 目标方向优先的模板排在前面：考研党先看到考研问题，求职党先看到岗位问题
    let goal = profile
        .and_then(|item| item.goal_direction.as_deref())
        .unwrap_or("undecided");
    let preferred: &[&str] = match goal {
        "kaoyan" | "baoyan" => &["考", "保研", "推免", "规划"],
        "employ" => &["岗位", "简历", "秋招", "面试"],
        "abroad" => &["留学", "语言"],
        _ => &[],
    };

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos() as usize)
        .unwrap_or(0);
    let mut pool: Vec<(usize, String)> = FALLBACK_POOL
        .iter()
        .enumerate()
        .map(|(index, template)| {
            let text = template.replace("{major}", &major);
            // 偏好命中给 0/1（排前），其余给 2；同档内用 seed 打散
            let rank = if preferred.iter().any(|word| text.contains(word)) {
                0
            } else {
                1
            };
            ((rank, (index + seed) % FALLBACK_POOL.len()), text)
        })
        .map(|((rank, jitter), text)| (rank * FALLBACK_POOL.len() + jitter, text))
        .collect();
    pool.sort_by_key(|(key, _)| *key);
    pool.into_iter()
        .map(|(_, text)| text)
        .take(count.max(4))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(major: Option<&str>, goal: Option<&str>) -> Profile {
        Profile {
            major: major.map(str::to_string),
            goal_direction: goal.map(str::to_string),
            skill_tags: vec!["java".to_string(), "mysql".to_string()],
            ..Profile::default()
        }
    }

    #[test]
    fn fallback_substitutes_major_and_returns_unique_items() {
        let items = fallback_items(Some(&profile(Some("软件工程"), Some("kaoyan"))), 8);
        assert_eq!(items.len(), 8);
        assert!(items.iter().any(|item| item.contains("软件工程")));
        let mut unique = items.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), items.len());
    }

    #[test]
    fn fallback_without_profile_uses_default_major() {
        // 请求条数 = 模板池大小：全量返回，断言不受随机抽样影响
        let items = fallback_items(None, FALLBACK_POOL.len());
        assert_eq!(items.len(), FALLBACK_POOL.len());
        assert!(items.iter().any(|item| item.contains("计算机")));
    }

    #[test]
    fn fallback_prefers_goal_related_templates_for_employ() {
        let items = fallback_items(Some(&profile(Some("软件工程"), Some("employ"))), 4);
        // 求职方向的前几条应围绕岗位/简历，而不是考研规划
        let head = items.first().cloned().unwrap_or_default();
        assert!(
            head.contains("岗位")
                || head.contains("简历")
                || head.contains("秋招")
                || head.contains("面试"),
            "head={head}"
        );
    }

    #[test]
    fn profile_map_keeps_only_relevant_fields() {
        let value = profile_map(Some(&profile(Some("软件工程"), Some("kaoyan"))));
        assert_eq!(value["major"], "软件工程");
        assert_eq!(value["goal_direction"], "kaoyan");
        assert!(value.get("student_no").is_none());
    }
}

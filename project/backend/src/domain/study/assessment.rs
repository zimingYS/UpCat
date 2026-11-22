//! 霍兰德职业兴趣测评领域模型与仓储端口。
//!
//! 量表题目落库（`holland_scale_items`，迁移 0049）：24 题 = RIASEC 六维 × 4 题，
//! 是作答校验与计分的单一事实源；`holland_results` 是只追加表：每次测评落一条新
//! 记录，不覆盖历史；「最近一次」按 `created_at DESC` 取，学生看板与测评页共用。
//!
//! 计分规则（[`score_answers`] 实现，服务端权威）：每题 0~4 五级评分，
//! 维度分 = 该维 4 题之和 × 6.25 → 0~100；兴趣代码 = 按维度分降序取前三维。

use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 六维兴趣代码（RIASEC）固定顺序；雷达图与兴趣代码都按此顺序生成。
pub const HOLLAND_DIMENSIONS: [&str; 6] = ["R", "I", "A", "S", "E", "C"];

/// 每维题目数（六维 × 4 = 24 题）。
pub const ITEMS_PER_DIMENSION: usize = 4;
/// 单题分值上限（0~4 五级评分）。
pub const MAX_ITEM_SCORE: f64 = 4.0;
/// 维度分换算系数：(4 题 × 4 分) × 6.25 = 100。
const DIMENSION_SCALE: f64 = 6.25;

/// 量表题目（`holland_scale_items` 一行）。
#[derive(Debug, Clone)]
pub struct ScaleItem {
    pub item_key: String,
    pub dimension: String,
    pub wording: String,
    pub sort_order: i32,
}

/// 完整量表：元信息 + 题目清单，`GET /me/holland/scale` 原样下发。
#[derive(Debug, Clone)]
pub struct HollandScale {
    pub name: String,
    pub version: String,
    pub basis: String,
    pub scoring_rule: String,
    pub items: Vec<ScaleItem>,
}

impl HollandScale {
    /// 量表元信息（题目之外的描述字段；题目由仓储提供）。
    pub fn meta() -> (String, String, String, String) {
        (
            "霍兰德职业兴趣量表（RIASEC）".to_string(),
            "v1.0（24 题版）".to_string(),
            "基于 John L. Holland 职业兴趣理论（RIASEC 六维模型）编制的 24 题简版量表".to_string(),
            "每维 4 题、0~4 五级评分；维度分 = 该维 4 题得分之和 × 6.25（0~100）；\
             兴趣代码 = 按维度分降序取前三维（同分按 R→I→A→S→E→C 固定顺序）"
                .to_string(),
        )
    }
}

/// 按量表对原始作答权威计分，返回 (scores JSON, 兴趣代码)。
///
/// 校验：作答键必须与量表题目一一对应（多/少都不接受），分值为 0~4 的整数。
/// 错误返回可读原因，由上层映射为 400。
pub fn score_answers(
    items: &[ScaleItem],
    answers: &Map<String, Value>,
) -> Result<(Value, String), String> {
    if items.is_empty() {
        return Err("量表未初始化".to_string());
    }
    if answers.len() != items.len() {
        return Err(format!(
            "作答题目数不符：应答 {} 题，实答 {} 题",
            items.len(),
            answers.len()
        ));
    }

    let mut sums: Vec<(&str, f64)> = HOLLAND_DIMENSIONS.iter().map(|d| (*d, 0.0)).collect();
    for item in items {
        let value = answers
            .get(&item.item_key)
            .ok_or_else(|| format!("缺少题目 {} 的作答", item.item_key))?;
        let score = value
            .as_f64()
            .filter(|v| v.fract() == 0.0 && (0.0..=MAX_ITEM_SCORE).contains(v))
            .ok_or_else(|| format!("题目 {} 分值必须是 0~4 的整数", item.item_key))?;
        let slot = sums
            .iter_mut()
            .find(|(d, _)| *d == item.dimension)
            .ok_or_else(|| format!("题目 {} 维度 {} 不在六维内", item.item_key, item.dimension))?;
        slot.1 += score;
    }

    let mut score_map = Map::new();
    // sort_by 为稳定排序：同分时保持 RIASEC 固有顺序，结果可复现。
    sums.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    for (dim, sum) in &sums {
        score_map.insert(
            (*dim).to_string(),
            Value::from((sum * DIMENSION_SCALE).round()),
        );
    }
    let code: String = sums.iter().take(3).map(|(d, _)| *d).collect();
    Ok((Value::Object(score_map), code))
}

#[derive(Debug, Clone)]
pub struct HollandResult {
    pub id: Uuid,
    pub code: String,
    pub answers: Value,
    pub scores: Value,
    pub created_at: DateTime<Utc>,
    /// AI 深度解读；为空表示尚未生成（前端展示「生成深度报告」按钮）。
    pub ai_report: Option<Value>,
}

/// 一次测评提交命令（分数与代码由 [`score_answers`] 权威计算，仓储只负责落库）。
#[derive(Debug, Clone)]
pub struct NewHollandResult {
    pub answers: Value,
    pub scores: Value,
    pub code: String,
}

#[async_trait::async_trait]
pub trait HollandRepo: Send + Sync {
    /// 量表题目清单（按 sort_order），作答校验与计分的事实源。
    async fn scale_items(&self) -> RepoResult<Vec<ScaleItem>>;
    /// 最近一次测评；未测评返回 None。
    async fn latest(&self, student_id: Uuid) -> RepoResult<Option<HollandResult>>;
    /// 只追加写入一条测评结果。
    async fn submit(&self, student_id: Uuid, input: &NewHollandResult)
    -> RepoResult<HollandResult>;
    /// 把 AI 深度解读写回指定测评记录（仅限本人记录）。
    async fn save_ai_report(&self, id: Uuid, student_id: Uuid, report: &Value) -> RepoResult<()>;
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn items() -> Vec<ScaleItem> {
        let mut out = Vec::new();
        for (i, dim) in HOLLAND_DIMENSIONS.iter().enumerate() {
            for k in 0..ITEMS_PER_DIMENSION {
                out.push(ScaleItem {
                    item_key: format!("{dim}{k}"),
                    dimension: (*dim).to_string(),
                    wording: String::new(),
                    sort_order: (i * ITEMS_PER_DIMENSION + k) as i32,
                });
            }
        }
        out
    }

    fn full_answers(per_dim: [f64; 4]) -> Map<String, Value> {
        let mut map = Map::new();
        for dim in HOLLAND_DIMENSIONS {
            for (k, v) in per_dim.iter().enumerate() {
                map.insert(format!("{dim}{k}"), json!(v));
            }
        }
        map
    }

    #[test]
    fn full_marks_give_100_and_ria_code() {
        let (scores, code) =
            score_answers(&items(), &full_answers([4.0, 4.0, 4.0, 4.0])).expect("score");
        assert_eq!(code, "RIA"); // 全满分 → 稳定排序取 RIASEC 前三
        for dim in HOLLAND_DIMENSIONS {
            assert_eq!(scores[dim], json!(100.0), "dim {dim}");
        }
    }

    #[test]
    fn mixed_scores_rank_and_round() {
        // R=1+2+3+4=10 → 62.5 → 63；I=0+0+4+4=8 → 50；其余 0。
        let mut answers = Map::new();
        for dim in HOLLAND_DIMENSIONS {
            for k in 0..ITEMS_PER_DIMENSION {
                answers.insert(format!("{dim}{k}"), json!(0));
            }
        }
        answers.insert("R0".into(), json!(1));
        answers.insert("R1".into(), json!(2));
        answers.insert("R2".into(), json!(3));
        answers.insert("R3".into(), json!(4));
        answers.insert("I2".into(), json!(4));
        answers.insert("I3".into(), json!(4));
        let (scores, code) = score_answers(&items(), &answers).expect("score");
        assert_eq!(scores["R"], json!(63.0));
        assert_eq!(scores["I"], json!(50.0));
        // R > I > 其余同分 0；稳定排序保持 RIASEC 固有顺序 → A 在 S 前
        assert_eq!(code, "RIA");
    }

    #[test]
    fn missing_or_unknown_keys_are_rejected() {
        let mut answers = full_answers([1.0, 1.0, 1.0, 1.0]);
        answers.remove("R0");
        assert!(score_answers(&items(), &answers).is_err());

        let mut answers = full_answers([1.0, 1.0, 1.0, 1.0]);
        answers.insert("X9".into(), json!(2));
        assert!(score_answers(&items(), &answers).is_err());
    }

    #[test]
    fn out_of_range_or_fractional_scores_are_rejected() {
        for bad in [json!(-1), json!(5), json!(2.5), json!("3"), json!(null)] {
            let mut answers = full_answers([1.0, 1.0, 1.0, 1.0]);
            answers.insert("R0".into(), bad.clone());
            assert!(
                score_answers(&items(), &answers).is_err(),
                "should reject {bad}"
            );
        }
    }
}

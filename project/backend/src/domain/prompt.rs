//! 提示词库领域模型与仓储端口。
//!
//! 系统提示词从「代码常量」升级为「管理端可编辑的资源」：运营改措辞不必重建镜像。
//! 代码里的 `prompts.py` 默认值退为兜底——库里没有、或该条被停用时按默认走。
//!
//! 三类语义（`category`）：
//! - `base`：基础规则，全局取 `sort_order` 最小的一条生效；
//! - `intent`：领域侧重，`slug` 为 `intent_<路由意图>`；
//! - `extra`：附加规则，按 `sort_order` 依次追加在基础规则之后（可多条叠加禁令）。

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 提示词记录。
#[derive(Debug, Clone)]
pub struct PromptTemplate {
    pub id: Uuid,
    /// 稳定标识（`base` / `intent_campus` / `extra_xxx`），AI 服务按它匹配用途。
    pub slug: String,
    pub title: String,
    /// `base` / `intent` / `extra`
    pub category: String,
    pub content: String,
    /// 停用后不下发给 AI 服务，代码默认值重新生效。
    pub enabled: bool,
    pub sort_order: i32,
    /// 最后修改人账号名（审计用）。
    pub updated_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 新建提示词命令。
#[derive(Debug, Clone)]
pub struct NewPrompt {
    pub slug: String,
    pub title: String,
    pub category: String,
    pub content: String,
    pub enabled: bool,
    pub sort_order: i32,
    pub updated_by: Option<String>,
}

/// 更新提示词命令（`None` 表示不改）。
#[derive(Debug, Clone, Default)]
pub struct PromptPatch {
    pub title: Option<String>,
    pub category: Option<String>,
    pub content: Option<String>,
    pub enabled: Option<bool>,
    pub sort_order: Option<i32>,
    pub updated_by: Option<String>,
}

/// 提示词仓储端口。
#[async_trait::async_trait]
pub trait PromptRepo: Send + Sync {
    /// 全量列表（管理端），按 `sort_order`、`created_at` 排序。
    async fn list(&self) -> RepoResult<Vec<PromptTemplate>>;
    /// 仅启用项（下发给 AI 服务）。
    async fn list_enabled(&self) -> RepoResult<Vec<PromptTemplate>>;
    async fn find(&self, id: Uuid) -> RepoResult<Option<PromptTemplate>>;
    async fn create(&self, cmd: &NewPrompt) -> RepoResult<PromptTemplate>;
    async fn update(&self, id: Uuid, patch: &PromptPatch) -> RepoResult<PromptTemplate>;
    async fn delete(&self, id: Uuid) -> RepoResult<bool>;
}

/// 允许的分类。
pub const PROMPT_CATEGORIES: [&str; 3] = ["base", "intent", "extra"];

/// 规范化 slug：小写、非 `[a-z0-9_]` 折叠为下划线、去首尾下划线。
///
/// 由标题自动派生时也走这里，保证「中文标题 → 可读 slug」不会产生非法字符。
pub fn normalize_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut last_underscore = false;
    for ch in raw.chars() {
        let ch = ch.to_ascii_lowercase();
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_underscore = false;
        } else if !last_underscore {
            out.push('_');
            last_underscore = true;
        }
    }
    out.trim_matches('_').to_string()
}

#[cfg(test)]
mod tests {
    use super::normalize_slug;

    #[test]
    fn slug_folds_separators() {
        assert_eq!(normalize_slug("Intent Campus"), "intent_campus");
        assert_eq!(normalize_slug("  extra--rule!! "), "extra_rule");
        assert_eq!(normalize_slug("a/b\\c"), "a_b_c");
    }
}

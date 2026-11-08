//! 标签领域模型与仓储端口。
//!
//! 用途：把「考研 / 保研 / 留学」这类业务标签从硬编码枚举改为可由管理员维护的字典，
//! 三端（学生 / 教师 / 管理）共用同一份标签数据。
//!
//! - `tags`：全局标签字典（`slug` 稳定用于筛选传参，`name` 可改用于展示）；
//! - `institution_tags`：院校与标签多对多（一所院校可有多个标签）。
//!
//! 本模块不涉及 HTTP 与 SQL，便于独立单测。

use uuid::Uuid;

/// 标签（管理端列表项，含引用计数）。
#[derive(Debug, Clone)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
    /// 稳定标识（前端筛选传参，如 `kaoyan` / `baoyan` / `liuxue`）。
    pub slug: String,
    /// 标签分类：`institution_tag` / `level` / `article_category`。
    pub kind: String,
    /// 展示颜色（十六进制，如 `#409EFF`）。
    pub color: String,
    pub sort: i32,
    pub enabled: bool,
    pub remark: Option<String>,
    /// 已关联的院校数量（删除前参考）。
    pub usage: i64,
}

/// 标签芯片（挂在院校上展示，仅必要字段）。
#[derive(Debug, Clone)]
pub struct TagChip {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub color: String,
}

/// 新建 / 更新标签命令。
#[derive(Debug, Clone)]
pub struct UpsertTag {
    pub name: String,
    pub slug: String,
    pub kind: String,
    pub color: String,
    pub sort: i32,
    pub enabled: bool,
    pub remark: Option<String>,
}

pub use crate::domain::ports::TagRepo;

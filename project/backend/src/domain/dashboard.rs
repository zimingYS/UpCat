//! 首页聚合的领域值对象。

/// 首页个人信息（承载空值语义）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DashboardProfile {
    pub display_name: Option<String>,
    pub school_name: Option<String>,
}

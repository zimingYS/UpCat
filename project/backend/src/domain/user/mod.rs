//! 用户实体与用户管理用例。

// 组同名子模块经 glob 门面保留旧路径 crate::domain::user::*
#[allow(clippy::module_inception)]
pub mod user;
pub mod user_manage;

pub use user::*;

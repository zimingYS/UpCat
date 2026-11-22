//! 认证与安全用例：登录注册、上下文令牌。

// 组同名子模块经 glob 门面保留旧路径 crate::application::auth::*
#[allow(clippy::module_inception)]
pub mod auth;
pub mod context_token;

pub use auth::*;

//! 认证与安全：登录注册、验证码。

// 组同名子模块经 glob 门面保留旧路径 crate::domain::auth::*
#[allow(clippy::module_inception)]
pub mod auth;
pub mod captcha;

pub use auth::*;

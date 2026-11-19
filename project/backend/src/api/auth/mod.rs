//! 认证与安全 HTTP 处理器：登录注册、鉴权中间件、通用中间件。

// 组同名子模块经 glob 门面保留旧路径 crate::api::auth::*
#[allow(clippy::module_inception)]
pub mod auth;
pub mod auth_middleware;
pub mod middleware;

pub use auth::*;

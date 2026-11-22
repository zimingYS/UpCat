//! HTTP 层：路由、中间件与处理器。
//!
//! 按功能分组（auth/user/job/study/ai/content/admin/platform）；
//! router 留在层根（路由装配）；旧的平铺路径经 `pub use` 门面保持可用。

pub mod admin;
pub mod ai;
// 旧路径残留 api/auth.rs 被外部句柄锁占用（未入模块树），显式指路避免 E0761 撞名
#[path = "auth/mod.rs"]
pub mod auth;
pub mod content;
pub mod job;
pub mod platform;
pub mod router;
pub mod study;
pub mod user;

pub use admin::{api_key, dashboard, monitor, ops, site, stats, tag};
pub use ai::{assistant, prompt, report};
pub use auth::{auth_middleware, middleware};
pub use content::{article, knowledge};
pub use job::{job_flow, resume};
pub use platform::{health, internal, notification, realtime};
pub use study::{assessment, consultation, destination, institution, plan};
pub use user::{avatar, user_manage};

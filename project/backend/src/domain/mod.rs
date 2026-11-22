//! 领域层：实体、端口 trait 与业务规则。
//!
//! 约束：`domain` 不依赖 `axum`/`sqlx`/`argon2`，仅依赖 `uuid`/`chrono`/`async-trait` 等基础类型。
//! 按功能分组（auth/user/job/study/ai/content/admin/platform）；
//! 旧的平铺路径经 `pub use` 门面保持可用。

pub mod admin;
pub mod ai;
pub mod auth;
pub mod content;
pub mod job;
pub mod platform;
pub mod ports;
pub mod study;
pub mod user;

pub use admin::{api_key, dashboard, stats, tag};
pub use ai::{agent_run, chat, prompt, report};
pub use auth::captcha;
pub use content::{article, knowledge};
pub use job::{job_flow, matching, resume};
pub use platform::notification;
pub use study::{assessment, consultation, destination, institution, plan};
pub use user::user_manage;

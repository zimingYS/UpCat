//! 应用层：编排用例，经端口调用存储与哈希/令牌。
//!
//! 不依赖 Axum 请求对象；失败语义统一，不泄露账号存在性。
//! 按功能分组（auth/job/study/ai/content/admin/platform）；
//! 旧的平铺路径经 `pub use` 门面保持可用。

pub mod admin;
pub mod ai;
pub mod auth;
pub mod content;
pub mod job;
pub mod platform;
pub mod study;

pub use admin::{api_key, dashboard, monitor, stats, tag, user_manage};
pub use ai::{ai_tools, assistant, prompt, report, suggestion};
pub use auth::context_token;
pub use content::{article, ingestion, knowledge};
pub use job::{job_flow, resume};
pub use platform::notification;
pub use study::{assessment, consultation, destination, institution, plan};

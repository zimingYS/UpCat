//! 领域层：实体、端口 trait 与业务规则。
//!
//! 约束：`domain` 不依赖 `axum`/`sqlx`/`argon2`，仅依赖 `uuid`/`chrono`/`async-trait` 等基础类型。

pub mod agent_run;
pub mod api_key;
pub mod article;
pub mod assessment;
pub mod auth;
pub mod captcha;
pub mod chat;
pub mod consultation;
pub mod dashboard;
pub mod destination;
pub mod institution;
pub mod job;
pub mod job_flow;
pub mod knowledge;
pub mod matching;
pub mod notification;
pub mod plan;
pub mod ports;
pub mod prompt;
pub mod report;
pub mod resume;
pub mod stats;
pub mod tag;
pub mod user;
pub mod user_manage;

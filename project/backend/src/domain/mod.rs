//! 领域层：实体、端口 trait 与业务规则。
//!
//! 约束：`domain` 不依赖 `axum`/`sqlx`/`argon2`，仅依赖 `uuid`/`chrono`/`async-trait` 等基础类型。

pub mod auth;
pub mod captcha;
pub mod dashboard;
pub mod institution;
pub mod knowledge;
pub mod notice;
pub mod notification;
pub mod ports;
pub mod regulation;
pub mod tag;
pub mod user;
pub mod user_manage;

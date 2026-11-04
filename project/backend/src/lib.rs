//! CampusLife 后端库入口。
//!
//! 分层：`api` -> `application` -> `domain`，`infrastructure` 提供外部能力适配，
//! `worker` 承载后台任务，`config`/`error`/`state` 提供跨层基础能力。

pub mod api;
pub mod application;
pub mod config;
pub mod domain;
pub mod error;
pub mod infrastructure;
pub mod seed;
pub mod state;
pub mod worker;

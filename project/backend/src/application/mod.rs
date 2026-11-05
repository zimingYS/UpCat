//! 应用层：编排用例，经端口调用存储与哈希/令牌。
//!
//! 不依赖 Axum 请求对象；失败语义统一，不泄露账号存在性。

pub mod auth;
pub mod dashboard;
pub mod dictionary;
pub mod hall;
pub mod ingestion;
pub mod knowledge;
pub mod mine;
pub mod notice;
pub mod notification;
pub mod profile;
pub mod repair;
pub mod regulation;
pub mod schedule;
pub mod todo;
pub mod user_manage;

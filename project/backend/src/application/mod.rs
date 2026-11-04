//! 应用层：编排用例，经端口调用存储与哈希/令牌。
//!
//! 不依赖 Axum 请求对象；失败语义统一，不泄露账号存在性。

pub mod auth;
pub mod dashboard;
pub mod ingestion;
pub mod knowledge;
pub mod repair;
pub mod schedule;

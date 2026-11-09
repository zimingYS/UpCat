//! 应用层：编排用例，经端口调用存储与哈希/令牌。
//!
//! 不依赖 Axum 请求对象；失败语义统一，不泄露账号存在性。

pub mod article;
pub mod api_key;
pub mod assistant;
pub mod auth;
pub mod consultation;
pub mod dashboard;
pub mod destination;
pub mod plan;
pub mod ingestion;
pub mod institution;
pub mod job;
pub mod knowledge;
pub mod notification;
pub mod report;
pub mod resume;
pub mod stats;
pub mod tag;
pub mod user_manage;
pub mod monitor;

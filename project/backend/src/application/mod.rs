//! 应用层：编排用例，经端口调用存储与哈希/令牌。
//!
//! 不依赖 Axum 请求对象；失败语义统一，不泄露账号存在性。

pub mod ai_tools;
pub mod api_key;
pub mod article;
pub mod assessment;
pub mod assistant;
pub mod auth;
pub mod consultation;
pub mod context_token;
pub mod dashboard;
pub mod destination;
pub mod ingestion;
pub mod institution;
pub mod job;
pub mod job_flow;
pub mod knowledge;
pub mod monitor;
pub mod notification;
pub mod plan;
pub mod prompt;
pub mod report;
pub mod resume;
pub mod stats;
pub mod suggestion;
pub mod tag;
pub mod user_manage;

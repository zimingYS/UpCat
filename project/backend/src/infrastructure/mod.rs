//! Infrastructure 层：数据库连接池、迁移、密码哈希、令牌与仓储适配。

pub mod ai_client;
pub mod audit_repo;
pub mod auth_repo;
pub mod captcha;
pub mod dashboard_repo;
pub mod database;
pub mod ingestion_repo;
pub mod knowledge_repo;
pub mod parser;
pub mod password;
pub mod repair_repo;
pub mod schedule_repo;
pub mod storage;
pub mod token;

//! Infrastructure 层：数据库连接池、迁移、密码哈希、令牌与仓储适配。
//!
//! 按功能分组（auth/job/study/ai/content/admin/platform）；
//! database/cache/storage 留在层根（横切管道）；
//! 旧的平铺路径经 `pub use` 门面保持可用。

pub mod admin;
pub mod ai;
pub mod auth;
pub mod cache;
pub mod content;
pub mod database;
pub mod job;
pub mod platform;
pub mod storage;
pub mod study;

pub use admin::{
    api_key_repo, audit_repo, balance_probe, dashboard_repo, runtime_key, site_repo, stats_repo,
    tag_repo, user_manage_repo,
};
pub use ai::{agent_run_repo, ai_client, ai_service, chat_repo, prompt_repo, report_repo};
pub use auth::{auth_repo, captcha, password, rate_limit, token};
pub use content::{article_repo, ingestion_repo, knowledge_repo, parser};
pub use job::{job_flow_repo, job_repo, resume_repo};
pub use platform::{notification_repo, realtime, ws_ticket};
pub use study::{
    assessment_repo, consultation_repo, destination_repo, institution_repo, plan_repo,
};

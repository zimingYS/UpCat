//! 应用共享状态。
//!
//! Handler 只能通过 `State<AppState>` 读取配置、连接池与认证服务，不得自行读取
//! 环境变量或创建连接池/服务。

use std::sync::Arc;

use crate::application::auth::AuthService;
use crate::application::dashboard::{AdminDashboardService, DashboardService};
use crate::application::ingestion::IngestionService;
use crate::application::institution::InstitutionService;
use crate::application::job::JobService;
use crate::application::knowledge::KnowledgeService;
use crate::application::notification::NotificationService;
use crate::application::tag::TagService;
use crate::application::user_manage::UserManageService;
use crate::config::AppConfig;
use crate::domain::institution::InstitutionRepo;
use crate::domain::job::JobRepo;
use crate::domain::knowledge::ChunkConfig;
use crate::domain::notification::NotificationRepo;
use crate::domain::ports::{
    AccountRepo, AdminDashboardRepo, AuditRepo, CaptchaIssuer, DocumentHasher, DocumentParser,
    DocumentStorage, EmbeddingProvider, IdentityRepo, IngestionJobRepo, KnowledgeRepo,
    PasswordHasher, SchoolRepo, SessionRepo, TokenService,
};
use crate::domain::tag::TagRepo;
use crate::domain::user_manage::UserManageRepo;
use crate::infrastructure::ai_client::OpenAiCompatibleClient;
use crate::infrastructure::audit_repo::SqlxAuditRepo;
use crate::infrastructure::auth_repo::{SqlxAccountRepo, SqlxIdentityRepo, SqlxSessionRepo};
use crate::infrastructure::captcha::PngCaptchaIssuer;
use crate::infrastructure::dashboard_repo::{SqlxAdminDashboardRepo, SqlxSchoolRepo};
use crate::infrastructure::database;
use crate::infrastructure::ingestion_repo::SqlxJobRepo as SqlxIngestionJobRepo;
use crate::infrastructure::institution_repo::SqlxInstitutionRepo;
use crate::infrastructure::job_repo::SqlxJobRepo;
use crate::infrastructure::knowledge_repo::SqlxKnowledgeRepo;
use crate::infrastructure::notification_repo::SqlxNotificationRepo;
use crate::infrastructure::parser::TextDocumentParser;
use crate::infrastructure::password::Argon2PasswordHasher;
use crate::infrastructure::storage::{LocalDocumentStorage, Sha256Hasher};
use crate::infrastructure::tag_repo::SqlxTagRepo;
use crate::infrastructure::token::OpaqueTokenService;
use crate::infrastructure::user_manage_repo::SqlxUserManageRepo;

/// 只读共享状态。
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<sqlx::PgPool>,
    pub auth: Arc<AuthService>,
    pub dashboard: Arc<DashboardService>,
    /// 管理员工作台（统计聚合，走 service/port，不在 handler 里直接查库）。
    pub admin_dashboard: Arc<AdminDashboardService>,
    /// 图形验证码签发器（发放时 handler 直接调用）。
    pub captcha: Arc<dyn CaptchaIssuer>,
    // ---- B6 知识库 ----
    pub knowledge: Arc<KnowledgeService>,
    pub ingestion: Arc<IngestionService>,
    pub storage: Arc<dyn DocumentStorage>,
    pub embedding: Arc<dyn EmbeddingProvider>,
    pub audit: Arc<dyn AuditRepo>,
    pub notification: Arc<NotificationService>,
    pub user_manage: Arc<UserManageService>,
    pub institution: Arc<InstitutionService>,
    /// 标签字典（考研 / 保研 / 留学…），管理端维护、三端共用。
    pub tag: Arc<TagService>,
    pub job: Arc<JobService>,
    pub schools: Arc<dyn SchoolRepo>,
}

/// 验证码缓存容量上限（进程内 moka）。
const CAPTCHA_CACHE_CAPACITY: u64 = 1000;

impl AppState {
    /// 同步装配状态；创建惰性连接池（不阻塞、不发起真实连接）与认证服务。
    pub fn new(config: AppConfig) -> Self {
        let captcha: Arc<dyn CaptchaIssuer> = Arc::new(PngCaptchaIssuer::new(
            config.captcha_ttl_seconds,
            CAPTCHA_CACHE_CAPACITY,
            config.captcha_length,
        ));
        Self::with_captcha_issuer(config, captcha)
    }

    /// 使用指定验证码签发器装配状态（供测试注入确定性签发器）。
    pub fn with_captcha_issuer(config: AppConfig, captcha: Arc<dyn CaptchaIssuer>) -> Self {
        let db = database::create_lazy_pool(&config);

        let hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2PasswordHasher::from_config(&config));
        let tokens: Arc<dyn TokenService> = Arc::new(OpaqueTokenService::new());
        let accounts: Arc<dyn AccountRepo> = Arc::new(SqlxAccountRepo::new(db.clone()));
        let sessions: Arc<dyn SessionRepo> = Arc::new(SqlxSessionRepo::new(db.clone()));
        let identities: Arc<dyn IdentityRepo> = Arc::new(SqlxIdentityRepo::new(db.clone()));

        let auth = Arc::new(AuthService::new(
            config.auth_token_ttl_seconds,
            hasher,
            tokens,
            accounts,
            sessions,
            identities,
            captcha.clone(),
            config.captcha_enabled,
        ));

        let schools: Arc<dyn SchoolRepo> = Arc::new(SqlxSchoolRepo::new(db.clone()));
        let dashboard = Arc::new(DashboardService::new(schools.clone()));

        let admin_dashboard_repo: Arc<dyn AdminDashboardRepo> =
            Arc::new(SqlxAdminDashboardRepo::new(db.clone()));
        let admin_dashboard = Arc::new(AdminDashboardService::new(admin_dashboard_repo));

        let storage: Arc<dyn DocumentStorage> =
            Arc::new(LocalDocumentStorage::new(config.storage_root.clone()));
        let embedding: Arc<dyn EmbeddingProvider> =
            Arc::new(OpenAiCompatibleClient::from_config(&config));
        let parser: Arc<dyn DocumentParser> = Arc::new(TextDocumentParser);
        let hasher: Arc<dyn DocumentHasher> = Arc::new(Sha256Hasher);
        let knowledge_repo: Arc<dyn KnowledgeRepo> = Arc::new(SqlxKnowledgeRepo::new(db.clone()));
        let ingestion_job_repo: Arc<dyn IngestionJobRepo> =
            Arc::new(SqlxIngestionJobRepo::new(db.clone()));
        let audit: Arc<dyn AuditRepo> = Arc::new(SqlxAuditRepo::new(db.clone()));

        let notification_repo: Arc<dyn NotificationRepo> =
            Arc::new(SqlxNotificationRepo::new(db.clone()));
        let notification = Arc::new(NotificationService::new(notification_repo));

        let user_manage_repo: Arc<dyn UserManageRepo> =
            Arc::new(SqlxUserManageRepo::new(db.clone()));
        let user_manage_hasher: Arc<dyn PasswordHasher> =
            Arc::new(Argon2PasswordHasher::from_config(&config));
        let user_manage = Arc::new(UserManageService::new(user_manage_repo, user_manage_hasher));

        let institution_repo: Arc<dyn InstitutionRepo> =
            Arc::new(SqlxInstitutionRepo::new(db.clone()));
        let institution = Arc::new(InstitutionService::new(institution_repo));

        let tag_repo: Arc<dyn TagRepo> = Arc::new(SqlxTagRepo::new(db.clone()));
        let tag = Arc::new(TagService::new(tag_repo));

        let job_post_repo: Arc<dyn JobRepo> = Arc::new(SqlxJobRepo::new(db.clone()));
        let job = Arc::new(JobService::new(job_post_repo));

        let chunk_config = ChunkConfig {
            max_chars: config.chunk_max_chars,
            overlap_chars: config.chunk_overlap_chars,
            min_chars: config.chunk_min_chars,
        };
        let knowledge = Arc::new(KnowledgeService::new(
            knowledge_repo.clone(),
            storage.clone(),
            audit.clone(),
            hasher,
            embedding.clone(),
            config.ingestion_max_attempts,
            config.max_document_size_mb.saturating_mul(1024 * 1024),
        ));
        let ingestion = Arc::new(IngestionService::new(
            knowledge_repo,
            ingestion_job_repo,
            storage.clone(),
            parser,
            embedding.clone(),
            chunk_config,
        ));

        Self {
            config: Arc::new(config),
            db,
            auth,
            dashboard,
            admin_dashboard,
            captcha,
            knowledge,
            ingestion,
            storage,
            embedding,
            audit,
            notification,
            user_manage,
            institution,
            tag,
            job,
            schools,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_with(url: &str) -> AppConfig {
        AppConfig::from_vars(|key| (key == "DATABASE_URL").then(|| url.to_string())).unwrap()
    }

    #[tokio::test]
    async fn new_builds_lazy_pool_without_connecting() {
        let state = AppState::new(config_with("postgres://demo:demo@localhost:5432/demo"));
        assert!(state.db.is_some());
        assert_eq!(state.config.app_port, 8080);
    }

    #[tokio::test]
    async fn new_assembles_auth_service() {
        let state = AppState::new(config_with("postgres://demo:demo@localhost:5432/demo"));
        assert!(Arc::strong_count(&state.auth) >= 1);
    }

    #[test]
    fn blank_url_is_rejected_at_config_layer() {
        let err = AppConfig::from_vars(|key| (key == "DATABASE_URL").then(|| "  ".to_string()))
            .unwrap_err();
        assert!(matches!(
            err,
            crate::config::ConfigError::MissingRequired { .. }
        ));
    }
}

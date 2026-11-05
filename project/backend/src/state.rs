//! 应用共享状态。
//!
//! Handler 只能通过 `State<AppState>` 读取配置、连接池与认证服务，不得自行读取
//! 环境变量或创建连接池/服务。

use std::sync::Arc;

use crate::application::auth::AuthService;
use crate::application::dashboard::DashboardService;
use crate::application::dictionary::DictionaryService;
use crate::application::hall::HallService;
use crate::application::ingestion::IngestionService;
use crate::application::knowledge::KnowledgeService;
use crate::application::mine::MineService;
use crate::application::notice::NoticeService;
use crate::application::notification::NotificationService;
use crate::application::profile::ProfileService;
use crate::application::regulation::RegulationService;
use crate::application::repair::RepairService;
use crate::application::schedule::ScheduleService;
use crate::application::todo::TodoService;
use crate::application::user_manage::UserManageService;
use crate::config::AppConfig;
use crate::domain::dictionary::DictRepo;
use crate::domain::hall::HallRepo;
use crate::domain::knowledge::ChunkConfig;
use crate::domain::mine::ApplicationRepo;
use crate::domain::notice::NoticeRepo;
use crate::domain::notification::NotificationRepo;
use crate::domain::profile::ProfileRepo;
use crate::domain::regulation::RegulationRepo;
use crate::domain::todo::TodoRepo;
use crate::domain::user_manage::UserManageRepo;
use crate::domain::ports::{
    AccountRepo, AuditRepo, CaptchaIssuer, CourseScheduleRepo, DocumentHasher, DocumentParser,
    DocumentStorage, EmbeddingProvider, IdentityRepo, IngestionJobRepo, KnowledgeRepo,
    PasswordHasher, RepairCategoryRepo, RepairEventRepo, RepairSummaryRepo, RepairTicketRepo,
    SchoolRepo, SectionTimeRepo, SemesterRepo, SessionRepo, TokenService,
};
use crate::infrastructure::ai_client::OpenAiCompatibleClient;
use crate::infrastructure::audit_repo::SqlxAuditRepo;
use crate::infrastructure::auth_repo::{SqlxAccountRepo, SqlxIdentityRepo, SqlxSessionRepo};
use crate::infrastructure::captcha::PngCaptchaIssuer;
use crate::infrastructure::dashboard_repo::{SqlxRepairSummaryRepo, SqlxSchoolRepo};
use crate::infrastructure::database;
use crate::infrastructure::dictionary_repo::SqlxDictRepo;
use crate::infrastructure::hall_repo::SqlxHallRepo;
use crate::infrastructure::ingestion_repo::SqlxJobRepo;
use crate::infrastructure::knowledge_repo::SqlxKnowledgeRepo;
use crate::infrastructure::mine_repo::SqlxApplicationRepo;
use crate::infrastructure::notice_repo::SqlxNoticeRepo;
use crate::infrastructure::notification_repo::SqlxNotificationRepo;
use crate::infrastructure::parser::TextDocumentParser;
use crate::infrastructure::password::Argon2PasswordHasher;
use crate::infrastructure::profile_repo::SqlxProfileRepo;
use crate::infrastructure::regulation_repo::SqlxRegulationRepo;
use crate::infrastructure::todo_repo::SqlxTodoRepo;
use crate::infrastructure::user_manage_repo::SqlxUserManageRepo;
use crate::infrastructure::repair_repo::{
    SqlxRepairCategoryRepo, SqlxRepairEventRepo, SqlxRepairTicketRepo,
};
use crate::infrastructure::schedule_repo::{
    SqlxCourseScheduleRepo, SqlxSectionTimeRepo, SqlxSemesterRepo,
};
use crate::infrastructure::storage::{LocalDocumentStorage, Sha256Hasher};
use crate::infrastructure::token::OpaqueTokenService;

/// 只读共享状态。
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<sqlx::PgPool>,
    pub auth: Arc<AuthService>,
    pub schedule: Arc<ScheduleService>,
    pub repair: Arc<RepairService>,
    pub regulation: Arc<RegulationService>,
    pub dashboard: Arc<DashboardService>,
    /// 图形验证码签发器（发放时 handler 直接调用）。
    pub captcha: Arc<dyn CaptchaIssuer>,
    // ---- B6 知识库 ----
    pub knowledge: Arc<KnowledgeService>,
    pub ingestion: Arc<IngestionService>,
    pub storage: Arc<dyn DocumentStorage>,
    pub embedding: Arc<dyn EmbeddingProvider>,
    pub audit: Arc<dyn AuditRepo>,
    pub dictionary: Arc<DictionaryService>,
    pub mine: Arc<MineService>,
    pub notice: Arc<NoticeService>,
    pub hall: Arc<HallService>,
    pub notification: Arc<NotificationService>,
    pub profile: Arc<ProfileService>,
    pub todo: Arc<TodoService>,
    pub user_manage: Arc<UserManageService>,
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

        let semesters: Arc<dyn SemesterRepo> = Arc::new(SqlxSemesterRepo::new(db.clone()));
        let section_times: Arc<dyn SectionTimeRepo> =
            Arc::new(SqlxSectionTimeRepo::new(db.clone()));
        let course_schedules: Arc<dyn CourseScheduleRepo> =
            Arc::new(SqlxCourseScheduleRepo::new(db.clone()));
        let schedule = Arc::new(ScheduleService::new(
            semesters,
            section_times,
            course_schedules,
        ));

        let repair_categories: Arc<dyn RepairCategoryRepo> =
            Arc::new(SqlxRepairCategoryRepo::new(db.clone()));
        let repair_tickets: Arc<dyn RepairTicketRepo> =
            Arc::new(SqlxRepairTicketRepo::new(db.clone()));
        let repair_events: Arc<dyn RepairEventRepo> =
            Arc::new(SqlxRepairEventRepo::new(db.clone()));
        let repair = Arc::new(RepairService::new(
            repair_categories,
            repair_tickets,
            repair_events,
        ));

        let regulation_repo: Arc<dyn RegulationRepo> =
            Arc::new(SqlxRegulationRepo::new(db.clone()));
        let regulation = Arc::new(RegulationService::new(regulation_repo));

        let schools: Arc<dyn SchoolRepo> = Arc::new(SqlxSchoolRepo::new(db.clone()));
        let repair_summaries: Arc<dyn RepairSummaryRepo> =
            Arc::new(SqlxRepairSummaryRepo::new(db.clone()));
        // 复用既有 schedule 实例：首页"今日课表"与课表端点保持同一取数与降级语义。
        let dashboard = Arc::new(DashboardService::new(
            schools.clone(),
            repair_summaries,
            schedule.clone(),
        ));

        let storage: Arc<dyn DocumentStorage> =
            Arc::new(LocalDocumentStorage::new(config.storage_root.clone()));
        let embedding: Arc<dyn EmbeddingProvider> =
            Arc::new(OpenAiCompatibleClient::from_config(&config));
        let parser: Arc<dyn DocumentParser> = Arc::new(TextDocumentParser);
        let hasher: Arc<dyn DocumentHasher> = Arc::new(Sha256Hasher);
        let knowledge_repo: Arc<dyn KnowledgeRepo> = Arc::new(SqlxKnowledgeRepo::new(db.clone()));
        let job_repo: Arc<dyn IngestionJobRepo> = Arc::new(SqlxJobRepo::new(db.clone()));
        let audit: Arc<dyn AuditRepo> = Arc::new(SqlxAuditRepo::new(db.clone()));

        let dict_repo: Arc<dyn DictRepo> = Arc::new(SqlxDictRepo::new(db.clone()));
        let dictionary = Arc::new(DictionaryService::new(dict_repo));

        let application_repo: Arc<dyn ApplicationRepo> =
            Arc::new(SqlxApplicationRepo::new(db.clone()));
        let mine = Arc::new(MineService::new(application_repo));

        let notice_repo: Arc<dyn NoticeRepo> = Arc::new(SqlxNoticeRepo::new(db.clone()));
        let notice = Arc::new(NoticeService::new(notice_repo));

        let notification_repo: Arc<dyn NotificationRepo> =
            Arc::new(SqlxNotificationRepo::new(db.clone()));
        let notification = Arc::new(NotificationService::new(notification_repo));

        let hall_repo: Arc<dyn HallRepo> = Arc::new(SqlxHallRepo::new(db.clone()));
        let hall = Arc::new(HallService::new(hall_repo));

        let profile_repo: Arc<dyn ProfileRepo> = Arc::new(SqlxProfileRepo::new(db.clone()));
        let profile = Arc::new(ProfileService::new(profile_repo));

        let todo_repo: Arc<dyn TodoRepo> = Arc::new(SqlxTodoRepo::new(db.clone()));
        let todo = Arc::new(TodoService::new(todo_repo));

        let user_manage_repo: Arc<dyn UserManageRepo> = Arc::new(SqlxUserManageRepo::new(db.clone()));
        let user_manage_hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2PasswordHasher::from_config(&config));
        let user_manage = Arc::new(UserManageService::new(user_manage_repo, user_manage_hasher));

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
            config.ingestion_max_attempts,
            config.max_document_size_mb.saturating_mul(1024 * 1024),
        ));
        let ingestion = Arc::new(IngestionService::new(
            knowledge_repo,
            job_repo,
            storage.clone(),
            parser,
            embedding.clone(),
            chunk_config,
        ));

        Self {
            config: Arc::new(config),
            db,
            auth,
            schedule,
            repair,
            regulation,
            dashboard,
            captcha,
            knowledge,
            ingestion,
            storage,
            embedding,
            audit,
            dictionary,
            mine,
            notice,
            hall,
            notification,
            profile,
            todo,
            user_manage,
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

    // 惰性连接池的创建需要 Tokio 运行时上下文（与 `#[tokio::main]` 启动环境一致）。
    #[tokio::test]
    async fn new_builds_lazy_pool_without_connecting() {
        let state = AppState::new(config_with("postgres://demo:demo@localhost:5432/demo"));
        assert!(state.db.is_some());
        assert_eq!(state.config.app_port, 8080);
    }

    #[tokio::test]
    async fn new_assembles_auth_service() {
        let state = AppState::new(config_with("postgres://demo:demo@localhost:5432/demo"));
        // 服务可用且未因装配 panic。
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

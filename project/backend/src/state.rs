//! 应用共享状态。
//!
//! Handler 只能通过 `State<AppState>` 读取配置、连接池与认证服务，不得自行读取
//! 环境变量或创建连接池/服务。

use std::sync::Arc;

use crate::application::api_key::ApiKeyService;
use crate::application::article::ArticleService;
use crate::application::assessment::AssessmentService;
use crate::application::assistant::AssistantService;
use crate::application::auth::AuthService;
use crate::application::consultation::ConsultationService;
use crate::application::dashboard::DashboardService;
use crate::application::destination::DestinationService;
use crate::application::ingestion::IngestionService;
use crate::application::institution::InstitutionService;
use crate::application::job::JobService;
use crate::application::job_flow::JobFlowService;
use crate::application::knowledge::KnowledgeService;
use crate::application::monitor::AgentRunService;
use crate::application::notification::NotificationService;
use crate::application::plan::PlanService;
use crate::application::prompt::PromptService;
use crate::application::report::ReportService;
use crate::application::resume::ResumeService;
use crate::application::stats::StatsService;
use crate::application::suggestion::SuggestionService;
use crate::application::tag::TagService;
use crate::application::user_manage::UserManageService;
use crate::config::AppConfig;
use crate::domain::agent_run::AgentRunRepo;
use crate::domain::api_key::{ApiKeyRepo, BalanceProbe};
use crate::domain::article::ArticleRepo;
use crate::domain::assessment::HollandRepo;
use crate::domain::chat::ChatRepo;
use crate::domain::consultation::ConsultationRepo;
use crate::domain::destination::DestinationRepo;
use crate::domain::institution::InstitutionRepo;
use crate::domain::job::JobRepo;
use crate::domain::job_flow::JobFlowRepo;
use crate::domain::knowledge::ChunkConfig;
use crate::domain::notification::NotificationRepo;
use crate::domain::plan::PlanRepo;
use crate::domain::ports::{
    AccountRepo, AuditRepo, BoardRepo, CaptchaIssuer, DocumentHasher, DocumentParser,
    DocumentStorage, EmbeddingProvider, IdentityRepo, IngestionJobRepo, KnowledgeRepo,
    PasswordHasher, SessionRepo, TokenService,
};
use crate::domain::prompt::PromptRepo;
use crate::domain::report::ReportRepo;
use crate::domain::resume::ResumeRepo;
use crate::domain::stats::StatsRepo;
use crate::domain::tag::TagRepo;
use crate::domain::user_manage::UserManageRepo;
use crate::infrastructure::agent_run_repo::SqlxAgentRunRepo;
use crate::infrastructure::ai_client::OpenAiCompatibleClient;
use crate::infrastructure::ai_service::AiServiceClient;
use crate::infrastructure::api_key_repo::SqlxApiKeyRepo;
use crate::infrastructure::article_repo::SqlxArticleRepo;
use crate::infrastructure::assessment_repo::SqlxHollandRepo;
use crate::infrastructure::audit_repo::SqlxAuditRepo;
use crate::infrastructure::auth_repo::{SqlxAccountRepo, SqlxIdentityRepo, SqlxSessionRepo};
use crate::infrastructure::balance_probe::ProviderBalanceProbe;
use crate::infrastructure::cache::RedisCache;
use crate::infrastructure::captcha::PngCaptchaIssuer;
use crate::infrastructure::chat_repo::SqlxChatRepo;
use crate::infrastructure::consultation_repo::SqlxConsultationRepo;
use crate::infrastructure::dashboard_repo::SqlxBoardRepo;
use crate::infrastructure::database;
use crate::infrastructure::destination_repo::SqlxDestinationRepo;
use crate::infrastructure::ingestion_repo::SqlxJobRepo as SqlxIngestionJobRepo;
use crate::infrastructure::institution_repo::SqlxInstitutionRepo;
use crate::infrastructure::job_flow_repo::SqlxJobFlowRepo;
use crate::infrastructure::job_repo::SqlxJobRepo;
use crate::infrastructure::knowledge_repo::SqlxKnowledgeRepo;
use crate::infrastructure::notification_repo::SqlxNotificationRepo;
use crate::infrastructure::parser::TextDocumentParser;
use crate::infrastructure::password::Argon2PasswordHasher;
use crate::infrastructure::plan_repo::SqlxPlanRepo;
use crate::infrastructure::prompt_repo::SqlxPromptRepo;
use crate::infrastructure::realtime::NotificationHub;
use crate::infrastructure::report_repo::SqlxReportRepo;
use crate::infrastructure::resume_repo::SqlxResumeRepo;
use crate::infrastructure::stats_repo::SqlxStatsRepo;
use crate::infrastructure::storage::{LocalDocumentStorage, Sha256Hasher};
use crate::infrastructure::tag_repo::SqlxTagRepo;
use crate::infrastructure::token::OpaqueTokenService;
use crate::infrastructure::user_manage_repo::SqlxUserManageRepo;
use crate::infrastructure::ws_ticket::WsTicketStore;

/// 只读共享状态。
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<sqlx::PgPool>,
    pub auth: Arc<AuthService>,
    pub dashboard: Arc<DashboardService>,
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
    /// 招聘流转（投递 / 面试 / Offer）管理端服务。
    pub job_flow: Arc<JobFlowService>,
    /// 管理端大盘聚合（Redis 缓存命中在 handler 层）。
    pub stats: Arc<StatsService>,
    /// 热点缓存；未配置 Redis 时自动降级，读写均为空操作。
    pub cache: Arc<RedisCache>,
    /// 实时事件总线（WebSocket 通知推送）。
    pub hub: Arc<NotificationHub>,
    /// 师生站内咨询（学生 ↔ 教师，独立于 AI 会话）。
    pub consultation: Arc<ConsultationService>,
    /// WebSocket 一次性连接票据（`POST /ws/ticket` 签发，建连时兑换）。
    pub ws_tickets: Arc<WsTicketStore>,
    // ---- 内容与审核域 ----
    pub article: Arc<ArticleService>,
    pub api_key: Arc<ApiKeyService>,
    /// 提示词库：管理端在线编辑，AI 服务经内网接口读启用项。
    pub prompt: Arc<PromptService>,
    pub resume: Arc<ResumeService>,
    pub report: Arc<ReportService>,
    /// 智能体运行记录（只读，数据由 AI 引擎写入）。
    pub monitor: Arc<AgentRunService>,
    // ---- AI 对话（Python 服务 + SSE 代理）----
    /// 会话与消息用例（落库在 Rust，Python 不写表）。
    pub assistant: Arc<AssistantService>,
    /// 首页候选问题推荐（LLM 个性化 + 模板池兜底，进程内缓存）。
    pub suggestion: Arc<SuggestionService>,
    /// Python AI 服务客户端；未配置 `AI_SERVICE_URL` 时 `configured()=false`。
    pub ai_service: Arc<AiServiceClient>,
    /// 进程装配时刻（系统信息页展示运行时长）。
    pub started_at: chrono::DateTime<chrono::Utc>,
    /// 升学规划（目标 / AI 规划 / 打卡）。
    pub plan: Arc<PlanService>,
    /// 毕业去向（学生登记 + 教师确认）。
    pub destination: Arc<DestinationService>,
    pub assessment: Arc<AssessmentService>,
    /// 登录安全限流（D-04）：用户名失败锁定 + 验证码 IP 限频。
    pub login_guard: Arc<crate::infrastructure::rate_limit::AuthRateLimiter>,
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

        let board_repo: Arc<dyn BoardRepo> = Arc::new(SqlxBoardRepo::new(db.clone()));
        let dashboard = Arc::new(DashboardService::new(board_repo.clone()));

        let storage: Arc<dyn DocumentStorage> =
            Arc::new(LocalDocumentStorage::new(config.storage_root.clone()));
        // API Key 仓储先建：向量化客户端要靠它按需回查管理端密钥（管理端为准）
        let api_key_repo: Arc<dyn ApiKeyRepo> = Arc::new(SqlxApiKeyRepo::new(db.clone()));
        let embedding: Arc<dyn EmbeddingProvider> = Arc::new(OpenAiCompatibleClient::from_config(
            &config,
            Some(api_key_repo.clone()),
        ));
        let parser: Arc<dyn DocumentParser> = Arc::new(TextDocumentParser);
        let hasher: Arc<dyn DocumentHasher> = Arc::new(Sha256Hasher);
        let knowledge_repo: Arc<dyn KnowledgeRepo> = Arc::new(SqlxKnowledgeRepo::new(db.clone()));
        let ingestion_job_repo: Arc<dyn IngestionJobRepo> =
            Arc::new(SqlxIngestionJobRepo::new(db.clone()));
        let audit: Arc<dyn AuditRepo> = Arc::new(SqlxAuditRepo::new(db.clone()));

        let notification_repo: Arc<dyn NotificationRepo> =
            Arc::new(SqlxNotificationRepo::new(db.clone()));
        let hub = Arc::new(NotificationHub::new());
        let notification = Arc::new(NotificationService::new(notification_repo, hub.clone()));
        // 师生咨询：写入消息后经同一个 hub 推 `chat.message`，复用通知落库（离线可见）
        let consultation_repo: Arc<dyn ConsultationRepo> =
            Arc::new(SqlxConsultationRepo::new(db.clone()));
        let consultation = Arc::new(ConsultationService::new(
            consultation_repo,
            notification.clone(),
            hub.clone(),
        ));
        // WebSocket 一次性连接票据（60 秒、单次有效，避免令牌进 URL）。
        let ws_tickets = Arc::new(WsTicketStore::new(std::time::Duration::from_secs(60)));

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

        let job_flow_repo: Arc<dyn JobFlowRepo> = Arc::new(SqlxJobFlowRepo::new(db.clone()));
        let job_flow = Arc::new(JobFlowService::new(job_flow_repo));

        let stats_repo: Arc<dyn StatsRepo> = Arc::new(SqlxStatsRepo::new(db.clone()));
        let stats = Arc::new(StatsService::new(stats_repo.clone()));

        let article_repo: Arc<dyn ArticleRepo> = Arc::new(SqlxArticleRepo::new(db.clone()));
        let article = Arc::new(ArticleService::new(
            article_repo,
            knowledge_repo.clone(),
            storage.clone(),
            hasher.clone(),
        ));
        let balance_probe: Arc<dyn BalanceProbe> =
            Arc::new(ProviderBalanceProbe::from_config(&config));
        let api_key = Arc::new(ApiKeyService::with_audit(
            api_key_repo,
            balance_probe,
            audit.clone(),
        ));
        let prompt_repo: Arc<dyn PromptRepo> = Arc::new(SqlxPromptRepo::new(db.clone()));
        let prompt = Arc::new(PromptService::new(prompt_repo));
        let resume_repo: Arc<dyn ResumeRepo> = Arc::new(SqlxResumeRepo::new(db.clone()));
        let ai_service = Arc::new(AiServiceClient::new(&config));
        let resume = Arc::new(ResumeService::new(
            resume_repo.clone(),
            ai_service.clone(),
            storage.clone(),
        ));
        let report_repo: Arc<dyn ReportRepo> = Arc::new(SqlxReportRepo::new(db.clone()));
        let report = Arc::new(ReportService::new(
            report_repo,
            stats_repo,
            resume_repo,
            ai_service.clone(),
        ));
        let agent_run_repo: Arc<dyn AgentRunRepo> = Arc::new(SqlxAgentRunRepo::new(db.clone()));
        let monitor = Arc::new(AgentRunService::new(agent_run_repo));
        let chat_repo: Arc<dyn ChatRepo> = Arc::new(SqlxChatRepo::new(db.clone()));
        let assistant = Arc::new(AssistantService::new(chat_repo.clone()));
        // 首页候选问题推荐：LLM 生成 + 模板池兜底，按用户缓存 3 分钟
        let suggestion = Arc::new(SuggestionService::new(chat_repo, ai_service.clone()));
        let cache = Arc::new(RedisCache::new(
            config.redis_url.clone(),
            config.cache_ttl_seconds,
        ));

        let plan_repo: Arc<dyn PlanRepo> = Arc::new(SqlxPlanRepo::new(db.clone()));
        let plan = Arc::new(PlanService::new(plan_repo, ai_service.clone()));
        let destination_repo: Arc<dyn DestinationRepo> =
            Arc::new(SqlxDestinationRepo::new(db.clone()));
        let destination = Arc::new(DestinationService::new(destination_repo));

        let holland_repo: Arc<dyn HollandRepo> = Arc::new(SqlxHollandRepo::new(db.clone()));
        let assessment = Arc::new(AssessmentService::new(holland_repo, ai_service.clone()));

        let started_at = chrono::Utc::now();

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
            config.rag_min_score,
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
            job_flow,
            stats,
            cache,
            hub,
            consultation,
            ws_tickets,
            article,
            api_key,
            prompt,
            resume,
            report,
            monitor,
            assistant,
            suggestion,
            ai_service,
            plan,
            destination,
            assessment,
            login_guard: Arc::new(crate::infrastructure::rate_limit::AuthRateLimiter::default()),
            started_at,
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

//! 应用配置加载与 fail-fast 校验。
//!
//! 配置来源为后端环境变量（可选经 `.env` 兜底）。必需项缺失时返回可读错误，
//! 由启动流程打印缺失项并非 0 退出，不 panic。敏感值（`DATABASE_URL`）
//! 在 `Debug` 输出中脱敏，禁止进入日志。

use std::fmt;
use thiserror::Error;

/// 运行时配置（只读）。
#[derive(Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub app_host: String,
    pub app_port: u16,
    pub rust_log: String,
    pub database_url: String,
    pub database_max_connections: u32,
    pub database_connect_timeout_seconds: u64,
    pub storage_root: String,
    pub max_document_size_mb: u64,
    pub max_image_size_mb: u64,
    pub cors_allowed_origins: Vec<String>,
    /// Redis 连接串（空表示不启用热点缓存，业务直连数据库）。
    pub redis_url: String,
    /// 热点缓存 TTL（秒）。
    pub cache_ttl_seconds: u64,
    /// 会话/令牌有效期（秒）。
    pub auth_token_ttl_seconds: u64,
    /// Argon2 内存代价（KiB）。
    pub auth_argon2_memory_kib: u32,
    /// Argon2 迭代次数。
    pub auth_argon2_iterations: u32,
    /// Argon2 并行度。
    pub auth_argon2_parallelism: u32,
    /// 图形验证码开关（默认开启；关闭时登录忽略验证码字段）。
    pub captcha_enabled: bool,
    /// 图形验证码有效期（秒）。
    pub captcha_ttl_seconds: u64,
    /// 图形验证码长度（字符数）。
    pub captcha_length: usize,
    // ---- B6 知识库 / AI Provider ----
    /// 模型供应商标识（仅诊断用，不进入业务分支）。
    pub ai_provider: String,
    /// 模型服务基础地址（空表示未配置，不发起外部请求）。
    pub ai_base_url: String,
    /// 模型服务密钥（仅内存；`Debug` 输出 `<redacted>`）。
    pub ai_api_key: String,
    /// 对话模型服务基础地址（Python AI 服务侧；空表示未配置）。
    pub llm_base_url: String,
    /// 对话模型服务密钥（Python AI 服务侧；`Debug` 输出 `<redacted>`）。
    pub llm_api_key: String,
    /// 对话模型名（Python AI 服务侧；系统信息页展示用）。
    pub llm_chat_model: String,
    /// 联网搜索密钥（火山引擎「豆包搜索」/ Doubao Search；空表示未配置）。
    ///
    /// 只用于冷启动导入管理端 `api_keys`：真正生效的值以管理端为准，
    /// Python 侧经 `/internal/tools/search-key` 回查（后台换 key 不用重启）。
    pub doubao_search_api_key: String,
    /// Chat 模型名（本轮能力预留）。
    pub ai_chat_model: String,
    /// Embedding 模型名（入库必填）。
    pub ai_embedding_model: String,
    /// Embedding 维度（须与迁移 `vector(1024)` 一致）。
    pub ai_embedding_dimensions: u32,
    pub ai_connect_timeout_seconds: u64,
    pub ai_request_timeout_seconds: u64,
    pub ai_max_retries: u32,
    pub ai_embedding_batch_size: usize,
    /// 向量检索的相关性门槛（余弦相似度，`0.0` 表示关掉门槛）。
    ///
    /// 低于它的候选片段直接丢弃：pgvector 的 `ORDER BY <=> LIMIT k` 只会「凑满 k 条」，
    /// 不相关片段也会被当作来源喂给模型，检索来源条数于是永远等于上限。
    pub rag_min_score: f32,
    // ---- Python AI 服务（对话 / SSE）----
    /// AI 服务基础地址（空表示未部署；此时聊天接口直接回"引擎未配置"，不报 5xx）。
    pub ai_service_url: String,
    /// 内网互信令牌：Rust → Python 的 `X-Internal-Token`，Python → Rust 的 `/internal/tools/rag` 用同一个值。
    pub internal_token: String,
    /// 用户上下文令牌有效期（秒）：`X-Context-Token` 只够一次会话内的多工具调用，
    /// 泄露窗口极小（见 docs/AI泛化能力设计.md §10.7）。
    pub context_token_ttl_seconds: u64,
    /// 单轮对话最长等待（含模型生成时间）。
    pub ai_service_timeout_seconds: u64,
    /// 是否随 API 启动进程内入库 Worker。
    pub ingestion_worker_enabled: bool,
    pub ingestion_worker_concurrency: usize,
    pub ingestion_poll_interval_ms: u64,
    pub ingestion_max_attempts: i32,
    pub ingestion_stale_seconds: u64,
    pub ingestion_heartbeat_seconds: u64,
    pub chunk_max_chars: usize,
    pub chunk_overlap_chars: usize,
    pub chunk_min_chars: usize,
    /// 启动时自动装载演示初始数据（默认 `APP_ENV != "production"` 即开启）。
    /// 生产环境按《数据库设计》§11 不使用演示账号，需显式开启。
    pub seed_demo_on_start: bool,
    /// 全局请求体上限（MB），须不小于单文件上限。
    pub max_request_body_mb: u64,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("app_env", &self.app_env)
            .field("app_host", &self.app_host)
            .field("app_port", &self.app_port)
            .field("rust_log", &self.rust_log)
            .field("database_url", &"<redacted>")
            .field("database_max_connections", &self.database_max_connections)
            .field(
                "database_connect_timeout_seconds",
                &self.database_connect_timeout_seconds,
            )
            .field("redis_url", &self.redis_url)
            .field("cache_ttl_seconds", &self.cache_ttl_seconds)
            .field("storage_root", &self.storage_root)
            .field("max_document_size_mb", &self.max_document_size_mb)
            .field("max_image_size_mb", &self.max_image_size_mb)
            .field("cors_allowed_origins", &self.cors_allowed_origins)
            .field("auth_token_ttl_seconds", &self.auth_token_ttl_seconds)
            .field("auth_argon2_memory_kib", &self.auth_argon2_memory_kib)
            .field("auth_argon2_iterations", &self.auth_argon2_iterations)
            .field("auth_argon2_parallelism", &self.auth_argon2_parallelism)
            .field("captcha_enabled", &self.captcha_enabled)
            .field("captcha_ttl_seconds", &self.captcha_ttl_seconds)
            .field("captcha_length", &self.captcha_length)
            .field("ai_provider", &self.ai_provider)
            .field("ai_base_url", &self.ai_base_url)
            .field("ai_api_key", &"<redacted>")
            .field("llm_base_url", &self.llm_base_url)
            .field("llm_api_key", &"<redacted>")
            .field("llm_chat_model", &self.llm_chat_model)
            .field("doubao_search_api_key", &"<redacted>")
            .field("ai_chat_model", &self.ai_chat_model)
            .field("ai_embedding_model", &self.ai_embedding_model)
            .field("ai_embedding_dimensions", &self.ai_embedding_dimensions)
            .field(
                "ai_connect_timeout_seconds",
                &self.ai_connect_timeout_seconds,
            )
            .field(
                "ai_request_timeout_seconds",
                &self.ai_request_timeout_seconds,
            )
            .field("ai_max_retries", &self.ai_max_retries)
            .field("ai_embedding_batch_size", &self.ai_embedding_batch_size)
            .field("rag_min_score", &self.rag_min_score)
            .field("ai_service_url", &self.ai_service_url)
            .field("internal_token", &"<redacted>")
            .field(
                "ai_service_timeout_seconds",
                &self.ai_service_timeout_seconds,
            )
            .field("ingestion_worker_enabled", &self.ingestion_worker_enabled)
            .field(
                "ingestion_worker_concurrency",
                &self.ingestion_worker_concurrency,
            )
            .field(
                "ingestion_poll_interval_ms",
                &self.ingestion_poll_interval_ms,
            )
            .field("ingestion_max_attempts", &self.ingestion_max_attempts)
            .field("ingestion_stale_seconds", &self.ingestion_stale_seconds)
            .field(
                "ingestion_heartbeat_seconds",
                &self.ingestion_heartbeat_seconds,
            )
            .field("chunk_max_chars", &self.chunk_max_chars)
            .field("chunk_overlap_chars", &self.chunk_overlap_chars)
            .field("chunk_min_chars", &self.chunk_min_chars)
            .field("seed_demo_on_start", &self.seed_demo_on_start)
            .field("max_request_body_mb", &self.max_request_body_mb)
            .finish()
    }
}

/// 配置加载错误。
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("缺少必需配置项 {name}，请在后端环境变量或 .env 中设置（{hint}）")]
    MissingRequired { name: String, hint: String },
    #[error("配置项 {name} 取值非法：{reason}")]
    InvalidValue { name: String, reason: String },
}

/// 认证相关安全默认值（待用户确认；缺失时采用并如实标注）。
const DEFAULT_AUTH_TOKEN_TTL_SECONDS: u64 = 86_400;
const MIN_AUTH_TOKEN_TTL_SECONDS: u64 = 60;
const DEFAULT_AUTH_ARGON2_MEMORY_KIB: u32 = 19_456;
const MIN_AUTH_ARGON2_MEMORY_KIB: u32 = 8_192;
const DEFAULT_AUTH_ARGON2_ITERATIONS: u32 = 2;
const MIN_AUTH_ARGON2_ITERATIONS: u32 = 1;
const DEFAULT_AUTH_ARGON2_PARALLELISM: u32 = 1;
const MIN_AUTH_ARGON2_PARALLELISM: u32 = 1;

// 图形验证码默认值（安全默认：默认开启）。
const DEFAULT_CAPTCHA_ENABLED: bool = true;
const DEFAULT_CAPTCHA_TTL_SECONDS: u64 = 300;
const MIN_CAPTCHA_TTL_SECONDS: u64 = 60;
const DEFAULT_CAPTCHA_LENGTH: usize = 4;
const MIN_CAPTCHA_LENGTH: usize = 4;
const MAX_CAPTCHA_LENGTH: usize = 6;

/// 域名片段 → 供应商展示名，只用于审计日志与前端「聊天尾巴」。
/// 未收录的网关回退成 host，绝不猜测成别家。
const PROVIDER_HINTS: &[(&str, &str)] = &[
    ("deepseek", "DeepSeek"),
    ("siliconflow", "硅基流动"),
    ("dashscope", "阿里云百炼"),
    ("aliyuncs", "阿里云百炼"),
    ("moonshot", "月之暗面"),
    ("bigmodel", "智谱"),
    ("zhipu", "智谱"),
    ("volces", "火山方舟"),
    ("volcengine", "火山方舟"),
    ("openai", "OpenAI"),
];

/// 从 OpenAI 兼容地址推导供应商名（`https://api.deepseek.com/v1` → `DeepSeek`）。
pub fn provider_label(base_url: &str) -> String {
    let host = base_url
        .split("://")
        .last()
        .unwrap_or(base_url)
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host.is_empty() {
        return "未配置".to_string();
    }
    for (fragment, label) in PROVIDER_HINTS {
        if host.contains(fragment) {
            return (*label).to_string();
        }
    }
    host
}

/// 供应商别名集合：用于把「管理端 `api_keys.provider`」与「当前配置的 base_url」对上。
///
/// 收进展示名、小写形式与域名三种写法——用户可能写「DeepSeek」也可能写「deepseek」
/// 或直接写域名。匹配用**完全相等**（仓储 `provider = ANY($1)`），不做模糊，
/// 避免把别家密钥错拿给本方使用。
pub fn provider_aliases(base_url: &str) -> Vec<String> {
    let label = provider_label(base_url);
    let host = base_url
        .split("://")
        .last()
        .unwrap_or(base_url)
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    let mut aliases = vec![label.clone(), label.to_lowercase()];
    if !host.is_empty() {
        aliases.push(host);
    }
    aliases.sort();
    aliases.dedup();
    aliases
}

impl AppConfig {
    /// AI 引擎是否已配置（地址与密钥同时具备才算可用）。
    /// 只用于诊断与前端提示，不参与业务分支：未配置时检索走关键词兜底、
    /// 报告走聚合模板，功能本身不降级为「不可用」。
    pub fn ai_configured(&self) -> bool {
        !self.ai_base_url.trim().is_empty() && !self.ai_api_key.trim().is_empty()
    }

    /// Python AI 服务是否已部署（只影响对话链路，不影响知识库入库）。
    pub fn ai_service_configured(&self) -> bool {
        !self.ai_service_url.trim().is_empty()
    }

    /// 向量化供应商展示名（前端「聊天尾巴」里标注检索由谁做）。
    ///
    /// 与对话供应商可能不同：对话走 Python → `LLM_BASE_URL`，向量走本服务 → `AI_BASE_URL`。
    pub fn embedding_provider(&self) -> String {
        provider_label(&self.ai_base_url)
    }

    /// 从进程环境变量加载（先尝试 `.env` 兜底）。
    pub fn from_env() -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv();
        Self::from_vars(|key| std::env::var(key).ok())
    }

    /// 从任意键值来源加载，便于单元测试与替换注入。
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = required(
            &get,
            "DATABASE_URL",
            "示例：postgres://user:pass@localhost:5432/campuslife",
        )?;

        let app_env = optional(&get, "APP_ENV", "development");
        // 演示初始数据：默认随开发环境启动装载；生产环境默认关闭（可显式覆盖）。
        let seed_demo_on_start = parse_bool(&get, "SEED_DEMO_ON_START", app_env != "production")?;

        let max_document_size_mb = parse_number(&get, "MAX_DOCUMENT_SIZE_MB", 20u64)?;
        let chunk_max_chars = parse_ranged(&get, "CHUNK_MAX_CHARS", 1000usize, 300, 2000)?;
        let chunk_overlap_chars = parse_ranged(
            &get,
            "CHUNK_OVERLAP_CHARS",
            150usize,
            0,
            chunk_max_chars / 2,
        )?;
        let chunk_min_chars = parse_bounded(&get, "CHUNK_MIN_CHARS", 50usize, 1)?;
        let max_request_body_mb =
            parse_number(&get, "MAX_REQUEST_BODY_MB", max_document_size_mb + 5)?;
        if max_request_body_mb < max_document_size_mb {
            return Err(ConfigError::InvalidValue {
                name: "MAX_REQUEST_BODY_MB".to_string(),
                reason: format!("不得小于 MAX_DOCUMENT_SIZE_MB（{max_document_size_mb}）"),
            });
        }
        let ingestion_stale_seconds = parse_bounded(&get, "INGESTION_STALE_SECONDS", 900u64, 120)?;
        let ingestion_heartbeat_seconds =
            parse_bounded(&get, "INGESTION_HEARTBEAT_SECONDS", 30u64, 5)?;
        if ingestion_heartbeat_seconds.saturating_mul(3) > ingestion_stale_seconds {
            return Err(ConfigError::InvalidValue {
                name: "INGESTION_HEARTBEAT_SECONDS".to_string(),
                reason: " heartbeat 间隔必须小于 stale 阈值的三分之一".to_string(),
            });
        }

        Ok(Self {
            app_env,
            app_host: optional(&get, "APP_HOST", "127.0.0.1"),
            app_port: parse_number(&get, "APP_PORT", 8080u16)?,
            rust_log: optional(&get, "RUST_LOG", "info,tower_http=info"),
            database_url,
            database_max_connections: parse_number(&get, "DATABASE_MAX_CONNECTIONS", 10u32)?,
            database_connect_timeout_seconds: parse_number(
                &get,
                "DATABASE_CONNECT_TIMEOUT_SECONDS",
                5u64,
            )?,
            redis_url: optional(&get, "REDIS_URL", ""),
            cache_ttl_seconds: parse_bounded(&get, "CACHE_TTL_SECONDS", 60u64, 5)?,
            storage_root: optional(&get, "STORAGE_ROOT", "./storage"),
            max_document_size_mb,
            max_image_size_mb: parse_number(&get, "MAX_IMAGE_SIZE_MB", 5u64)?,
            cors_allowed_origins: parse_list(&get, "CORS_ALLOWED_ORIGINS"),
            auth_token_ttl_seconds: parse_bounded(
                &get,
                "AUTH_TOKEN_TTL_SECONDS",
                DEFAULT_AUTH_TOKEN_TTL_SECONDS,
                MIN_AUTH_TOKEN_TTL_SECONDS,
            )?,
            auth_argon2_memory_kib: parse_bounded(
                &get,
                "AUTH_ARGON2_MEMORY_KIB",
                DEFAULT_AUTH_ARGON2_MEMORY_KIB,
                MIN_AUTH_ARGON2_MEMORY_KIB,
            )?,
            auth_argon2_iterations: parse_bounded(
                &get,
                "AUTH_ARGON2_ITERATIONS",
                DEFAULT_AUTH_ARGON2_ITERATIONS,
                MIN_AUTH_ARGON2_ITERATIONS,
            )?,
            auth_argon2_parallelism: parse_bounded(
                &get,
                "AUTH_ARGON2_PARALLELISM",
                DEFAULT_AUTH_ARGON2_PARALLELISM,
                MIN_AUTH_ARGON2_PARALLELISM,
            )?,
            captcha_enabled: parse_bool(&get, "CAPTCHA_ENABLED", DEFAULT_CAPTCHA_ENABLED)?,
            captcha_ttl_seconds: parse_bounded(
                &get,
                "CAPTCHA_TTL_SECONDS",
                DEFAULT_CAPTCHA_TTL_SECONDS,
                MIN_CAPTCHA_TTL_SECONDS,
            )?,
            captcha_length: parse_ranged(
                &get,
                "CAPTCHA_LENGTH",
                DEFAULT_CAPTCHA_LENGTH,
                MIN_CAPTCHA_LENGTH,
                MAX_CAPTCHA_LENGTH,
            )?,
            ai_provider: optional(&get, "AI_PROVIDER", "openai_compatible"),
            ai_base_url: optional(&get, "AI_BASE_URL", ""),
            ai_api_key: optional(&get, "AI_API_KEY", ""),
            llm_base_url: optional(&get, "LLM_BASE_URL", ""),
            llm_api_key: optional(&get, "LLM_API_KEY", ""),
            llm_chat_model: optional(&get, "LLM_MODEL", ""),
            doubao_search_api_key: optional(&get, "DOUBAO_SEARCH_API_KEY", ""),
            ai_chat_model: optional(&get, "AI_CHAT_MODEL", ""),
            ai_embedding_model: optional(&get, "AI_EMBEDDING_MODEL", ""),
            ai_embedding_dimensions: parse_ranged(
                &get,
                "AI_EMBEDDING_DIMENSIONS",
                1024u32,
                1,
                4096,
            )?,
            ai_connect_timeout_seconds: parse_bounded(&get, "AI_CONNECT_TIMEOUT_SECONDS", 5u64, 1)?,
            ai_request_timeout_seconds: parse_bounded(
                &get,
                "AI_REQUEST_TIMEOUT_SECONDS",
                30u64,
                5,
            )?,
            ai_max_retries: parse_ranged(&get, "AI_MAX_RETRIES", 2u32, 0, 5)?,
            ai_embedding_batch_size: parse_ranged(&get, "AI_EMBEDDING_BATCH_SIZE", 16usize, 1, 64)?,
            // bge-m3 的相似度分布被压缩在 0.4~0.6 之间，0.45 能挡掉明显不相关的尾部，
            // 又不至于把正常命中一起清掉；实测可按需上调。
            rag_min_score: parse_ranged(&get, "RAG_MIN_SCORE", 0.45f32, 0.0, 1.0)?,
            ai_service_url: optional(&get, "AI_SERVICE_URL", ""),
            internal_token: optional(&get, "INTERNAL_TOKEN", ""),
            context_token_ttl_seconds: parse_bounded(&get, "CONTEXT_TOKEN_TTL", 60u64, 5)?,
            ai_service_timeout_seconds: parse_bounded(
                &get,
                "AI_SERVICE_TIMEOUT_SECONDS",
                120u64,
                5,
            )?,
            ingestion_worker_enabled: parse_bool(&get, "INGESTION_WORKER_ENABLED", true)?,
            ingestion_worker_concurrency: parse_ranged(
                &get,
                "INGESTION_WORKER_CONCURRENCY",
                1usize,
                1,
                2,
            )?,
            ingestion_poll_interval_ms: parse_bounded(
                &get,
                "INGESTION_POLL_INTERVAL_MS",
                2000u64,
                500,
            )?,
            ingestion_max_attempts: parse_ranged(&get, "INGESTION_MAX_ATTEMPTS", 3i32, 1, 10)?,
            ingestion_stale_seconds,
            ingestion_heartbeat_seconds,
            chunk_max_chars,
            chunk_overlap_chars,
            chunk_min_chars,
            seed_demo_on_start,
            max_request_body_mb,
        })
    }
}

fn required<F: Fn(&str) -> Option<String>>(
    get: &F,
    name: &str,
    hint: &str,
) -> Result<String, ConfigError> {
    match get(name) {
        Some(value) if !value.trim().is_empty() => Ok(value.trim().to_string()),
        _ => Err(ConfigError::MissingRequired {
            name: name.to_string(),
            hint: hint.to_string(),
        }),
    }
}

fn optional<F: Fn(&str) -> Option<String>>(get: &F, name: &str, default: &str) -> String {
    match get(name) {
        Some(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => default.to_string(),
    }
}

fn parse_number<F, T>(get: &F, name: &str, default: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr,
    T::Err: fmt::Display,
{
    match get(name) {
        Some(value) if !value.trim().is_empty() => {
            value
                .trim()
                .parse::<T>()
                .map_err(|err| ConfigError::InvalidValue {
                    name: name.to_string(),
                    reason: err.to_string(),
                })
        }
        _ => Ok(default),
    }
}

/// 解析数值并校验不低于安全基线（`min`）。
fn parse_bounded<F, T>(get: &F, name: &str, default: T, min: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr + PartialOrd + fmt::Display,
    T::Err: fmt::Display,
{
    let value = parse_number(get, name, default)?;
    if value < min {
        return Err(ConfigError::InvalidValue {
            name: name.to_string(),
            reason: format!("不得低于安全基线 {min}，当前值 {value}"),
        });
    }
    Ok(value)
}

/// 解析布尔开关（`true`/`false`，大小写不敏感）；空值取默认。
fn parse_bool<F: Fn(&str) -> Option<String>>(
    get: &F,
    name: &str,
    default: bool,
) -> Result<bool, ConfigError> {
    match get(name) {
        Some(value) if !value.trim().is_empty() => match value.trim().to_ascii_lowercase().as_str()
        {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(ConfigError::InvalidValue {
                name: name.to_string(),
                reason: format!("仅允许 true/false，当前值 {other}"),
            }),
        },
        _ => Ok(default),
    }
}

/// 解析数值并校验落在 `[min, max]` 闭区间内。
fn parse_ranged<F, T>(get: &F, name: &str, default: T, min: T, max: T) -> Result<T, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr + PartialOrd + fmt::Display,
    T::Err: fmt::Display,
{
    let value = parse_number(get, name, default)?;
    if value < min || value > max {
        return Err(ConfigError::InvalidValue {
            name: name.to_string(),
            reason: format!("必须在 {min}..={max} 之间，当前值 {value}"),
        });
    }
    Ok(value)
}

fn parse_list<F: Fn(&str) -> Option<String>>(get: &F, name: &str) -> Vec<String> {
    match get(name) {
        Some(value) => value
            .split(',')
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect(),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn load(pairs: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        AppConfig::from_vars(|key| map.get(key).cloned())
    }

    const FAKE_URL: &str = "postgres://demo:demo@localhost:5432/demo";

    #[test]
    fn provider_label_maps_known_hosts_and_falls_back_to_host() {
        assert_eq!(provider_label("https://api.deepseek.com/v1"), "DeepSeek");
        assert_eq!(provider_label("https://api.siliconflow.cn/v1"), "硅基流动");
        assert_eq!(provider_label("http://127.0.0.1:8000/v1"), "127.0.0.1");
        assert_eq!(provider_label(""), "未配置");
    }

    #[test]
    fn missing_database_url_reports_item_name() {
        let err = load(&[]).unwrap_err();
        match err {
            ConfigError::MissingRequired { name, .. } => assert_eq!(name, "DATABASE_URL"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn missing_optional_uses_defaults() {
        let config = load(&[("DATABASE_URL", FAKE_URL)]).unwrap();
        assert_eq!(config.app_env, "development");
        assert_eq!(config.app_host, "127.0.0.1");
        assert_eq!(config.app_port, 8080);
        assert_eq!(config.database_max_connections, 10);
        assert_eq!(config.database_connect_timeout_seconds, 5);
        assert_eq!(config.max_document_size_mb, 20);
        assert!(config.cors_allowed_origins.is_empty());
        // 认证默认值（待确认，先采用安全默认）。
        assert_eq!(config.auth_token_ttl_seconds, 86_400);
        assert_eq!(config.auth_argon2_memory_kib, 19_456);
        assert_eq!(config.auth_argon2_iterations, 2);
        assert_eq!(config.auth_argon2_parallelism, 1);
        // 图形验证码默认值（默认开启）。
        assert!(config.captcha_enabled);
        assert_eq!(config.captcha_ttl_seconds, 300);
        assert_eq!(config.captcha_length, 4);
        // B6 知识库 / AI Provider 默认值。
        assert_eq!(config.ai_provider, "openai_compatible");
        assert!(config.ai_base_url.is_empty());
        assert!(config.ai_api_key.is_empty());
        assert_eq!(config.ai_embedding_dimensions, 1024);
        assert_eq!(config.ai_connect_timeout_seconds, 5);
        assert_eq!(config.ai_request_timeout_seconds, 30);
        assert_eq!(config.ai_max_retries, 2);
        assert_eq!(config.ai_embedding_batch_size, 16);
        assert!(config.ingestion_worker_enabled);
        assert_eq!(config.ingestion_worker_concurrency, 1);
        assert_eq!(config.ingestion_poll_interval_ms, 2000);
        assert_eq!(config.ingestion_max_attempts, 3);
        assert_eq!(config.ingestion_stale_seconds, 900);
        assert_eq!(config.ingestion_heartbeat_seconds, 30);
        assert_eq!(config.chunk_max_chars, 1000);
        assert_eq!(config.chunk_overlap_chars, 150);
        assert_eq!(config.chunk_min_chars, 50);
        assert_eq!(config.max_request_body_mb, 25);
        // 演示初始数据：开发环境默认开启。
        assert!(config.seed_demo_on_start);
    }

    #[test]
    fn seed_demo_disabled_in_production() {
        let config = load(&[("DATABASE_URL", FAKE_URL), ("APP_ENV", "production")]).unwrap();
        assert_eq!(config.app_env, "production");
        assert!(!config.seed_demo_on_start);
    }

    #[test]
    fn seed_demo_flag_overrides_env_default() {
        // 生产环境显式开启（比赛演示部署场景）。
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("APP_ENV", "production"),
            ("SEED_DEMO_ON_START", "true"),
        ])
        .unwrap();
        assert!(config.seed_demo_on_start);
        // 开发环境显式关闭（对接共享库时避免重复装载）。
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("APP_ENV", "development"),
            ("SEED_DEMO_ON_START", "false"),
        ])
        .unwrap();
        assert!(!config.seed_demo_on_start);
    }

    #[test]
    fn invalid_port_reports_error() {
        let err = load(&[("DATABASE_URL", FAKE_URL), ("APP_PORT", "not-a-number")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "APP_PORT"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn auth_values_below_baseline_are_rejected() {
        let err =
            load(&[("DATABASE_URL", FAKE_URL), ("AUTH_TOKEN_TTL_SECONDS", "10")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "AUTH_TOKEN_TTL_SECONDS"),
            other => panic!("unexpected error: {other:?}"),
        }

        let err = load(&[("DATABASE_URL", FAKE_URL), ("AUTH_ARGON2_ITERATIONS", "0")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "AUTH_ARGON2_ITERATIONS"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn auth_values_can_be_overridden() {
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("AUTH_TOKEN_TTL_SECONDS", "3600"),
            ("AUTH_ARGON2_MEMORY_KIB", "16384"),
        ])
        .unwrap();
        assert_eq!(config.auth_token_ttl_seconds, 3600);
        assert_eq!(config.auth_argon2_memory_kib, 16384);
    }

    #[test]
    fn cors_list_is_parsed_and_trimmed() {
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            (
                "CORS_ALLOWED_ORIGINS",
                "http://localhost:5173, http://localhost:4173",
            ),
        ])
        .unwrap();
        assert_eq!(
            config.cors_allowed_origins,
            vec![
                "http://localhost:5173".to_string(),
                "http://localhost:4173".to_string()
            ]
        );
    }

    #[test]
    fn debug_output_redacts_database_url() {
        let config = load(&[("DATABASE_URL", "postgres://user:secret@db")]).unwrap();
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("secret"));
        assert!(rendered.contains("<redacted>"));
    }

    #[test]
    fn captcha_ttl_below_baseline_is_rejected() {
        let err = load(&[("DATABASE_URL", FAKE_URL), ("CAPTCHA_TTL_SECONDS", "59")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CAPTCHA_TTL_SECONDS"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn captcha_length_out_of_range_is_rejected() {
        for invalid in ["3", "7"] {
            let err = load(&[("DATABASE_URL", FAKE_URL), ("CAPTCHA_LENGTH", invalid)]).unwrap_err();
            match err {
                ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CAPTCHA_LENGTH"),
                other => panic!("unexpected error: {other:?}"),
            }
        }
    }

    #[test]
    fn captcha_values_parse_and_debug_has_no_sensitive_answer() {
        let config = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("CAPTCHA_ENABLED", "false"),
            ("CAPTCHA_TTL_SECONDS", "120"),
            ("CAPTCHA_LENGTH", "5"),
        ])
        .unwrap();
        assert!(!config.captcha_enabled);
        assert_eq!(config.captcha_ttl_seconds, 120);
        assert_eq!(config.captcha_length, 5);

        // Debug 输出仅含开关与数值，不含任何答案/密钥类敏感字段。
        let rendered = format!("{config:?}");
        assert!(rendered.contains("captcha_enabled"));
        assert!(rendered.contains("captcha_ttl_seconds"));
        assert!(rendered.contains("captcha_length"));
        assert!(!rendered.to_lowercase().contains("answer"));
    }

    #[test]
    fn invalid_captcha_enabled_value_is_rejected() {
        let err = load(&[("DATABASE_URL", FAKE_URL), ("CAPTCHA_ENABLED", "yes")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CAPTCHA_ENABLED"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn ai_api_key_is_redacted_in_debug() {
        let config = load(&[("DATABASE_URL", FAKE_URL), ("AI_API_KEY", "sk-live-secret")]).unwrap();
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("sk-live-secret"));
        assert!(rendered.contains("ai_api_key"));
        assert!(rendered.contains("<redacted>"));
    }

    #[test]
    fn ai_config_missing_does_not_fail_startup() {
        let config = load(&[("DATABASE_URL", FAKE_URL)]).unwrap();
        assert!(config.ai_base_url.is_empty());
        assert!(config.ai_api_key.is_empty());
        assert!(config.ai_embedding_model.is_empty());
    }

    #[test]
    fn ingestion_ranges_are_enforced() {
        let err = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("INGESTION_WORKER_CONCURRENCY", "3"),
        ])
        .unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => {
                assert_eq!(name, "INGESTION_WORKER_CONCURRENCY")
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let err = load(&[
            ("DATABASE_URL", FAKE_URL),
            ("INGESTION_HEARTBEAT_SECONDS", "400"),
        ])
        .unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => {
                assert_eq!(name, "INGESTION_HEARTBEAT_SECONDS")
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let err = load(&[("DATABASE_URL", FAKE_URL), ("MAX_REQUEST_BODY_MB", "10")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "MAX_REQUEST_BODY_MB"),
            other => panic!("unexpected error: {other:?}"),
        }

        let err = load(&[("DATABASE_URL", FAKE_URL), ("CHUNK_MAX_CHARS", "100")]).unwrap_err();
        match err {
            ConfigError::InvalidValue { name, .. } => assert_eq!(name, "CHUNK_MAX_CHARS"),
            other => panic!("unexpected error: {other:?}"),
        }
    }
}

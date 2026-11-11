//! OpenAI 兼容 Chat / Embedding 客户端。
//!
//! 失败分类受控，且**不透传**上游报文、URL 与密钥；仅在结构化日志记录分类与耗时。

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::domain::api_key::ApiKeyRepo;
use crate::domain::ports::{ChatMessage, ChatProvider, EmbeddingProvider, ProviderError};
use crate::infrastructure::runtime_key::RuntimeKey;

/// OpenAI 兼容客户端（Chat + Embedding 共用一个 key）。
///
/// 密钥不再在构造时冻结：`key` 每次调用前解析（管理端为准、环境变量兜底、
/// 60 秒缓存），后台换 key 不用重启进程。
#[derive(Clone)]
pub struct OpenAiCompatibleClient {
    base_url: String,
    key: Arc<RuntimeKey>,
    chat_model: String,
    embedding_model: String,
    dimensions: usize,
    batch_size: usize,
    max_retries: u32,
    http: reqwest::Client,
}

impl fmt::Debug for OpenAiCompatibleClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAiCompatibleClient")
            .field("base_url", &self.base_url)
            .field("api_key", &"<redacted>")
            .field("chat_model", &self.chat_model)
            .field("embedding_model", &self.embedding_model)
            .field("dimensions", &self.dimensions)
            .field("batch_size", &self.batch_size)
            .field("max_retries", &self.max_retries)
            .finish()
    }
}

impl OpenAiCompatibleClient {
    /// 从配置构造；AI 配置缺失时仍可构造，调用时返回 `NotConfigured`。
    ///
    /// `repo` 用于运行时按供应商别名回查管理端密钥；传 `None` 时只用环境变量。
    pub fn from_config(config: &AppConfig, repo: Option<Arc<dyn ApiKeyRepo>>) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(config.ai_connect_timeout_seconds))
            .timeout(Duration::from_secs(config.ai_request_timeout_seconds))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        let key = Arc::new(RuntimeKey::new(
            config.ai_api_key.clone(),
            repo,
            crate::config::provider_aliases(&config.ai_base_url),
        ));

        Self {
            base_url: config.ai_base_url.trim_end_matches('/').to_string(),
            key,
            chat_model: config.ai_chat_model.clone(),
            embedding_model: config.ai_embedding_model.clone(),
            dimensions: config.ai_embedding_dimensions as usize,
            batch_size: config.ai_embedding_batch_size.max(1),
            max_retries: config.ai_max_retries,
            http,
        }
    }

    /// 能力是否启用：只看地址与模型名（密钥在调用时解析，可能是管理端给的）。
    fn embedding_ready(&self) -> bool {
        !self.base_url.is_empty() && !self.embedding_model.is_empty()
    }

    fn chat_ready(&self) -> bool {
        !self.base_url.is_empty() && !self.chat_model.is_empty()
    }

    /// 取本次调用要用的密钥；空串即「未配置」。
    async fn resolve_key(&self) -> Result<String, ProviderError> {
        let key = self.key.get().await;
        if key.trim().is_empty() {
            return Err(ProviderError::NotConfigured);
        }
        Ok(key)
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}/{path}", self.base_url)
    }

    fn backoff(attempt: u32) -> Duration {
        let base_ms = 200u64.saturating_mul(1u64 << attempt.min(6));
        let jitter_ms = (rand::random::<u64>() % 100).max(1);
        Duration::from_millis(base_ms + jitter_ms)
    }
}

#[derive(Serialize)]
struct EmbeddingRequest<'a> {
    model: &'a str,
    input: &'a [String],
}

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingItem>,
}

#[derive(Deserialize)]
struct EmbeddingItem {
    embedding: Vec<f32>,
}

#[async_trait]
impl EmbeddingProvider for OpenAiCompatibleClient {
    fn model_id(&self) -> &str {
        &self.embedding_model
    }

    fn dimensions(&self) -> usize {
        self.dimensions
    }

    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, ProviderError> {
        if !self.embedding_ready() {
            return Err(ProviderError::NotConfigured);
        }
        let api_key = self.resolve_key().await?;

        let mut vectors = Vec::with_capacity(texts.len());
        for batch in texts.chunks(self.batch_size) {
            let request = EmbeddingRequest {
                model: &self.embedding_model,
                input: batch,
            };

            let mut attempt = 0u32;
            let response = loop {
                let started = std::time::Instant::now();
                let result = self
                    .http
                    .post(self.endpoint("embeddings"))
                    .bearer_auth(&api_key)
                    .json(&request)
                    .send()
                    .await;
                tracing::debug!(
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    attempt = attempt,
                    "embedding request finished"
                );

                match result {
                    Ok(response) => {
                        let status = response.status();
                        if status.is_success() {
                            break response;
                        }
                        let error = match status.as_u16() {
                            401 | 403 => ProviderError::Unauthorized,
                            429 => ProviderError::RateLimited,
                            500..=599 => ProviderError::Upstream,
                            _ => ProviderError::InvalidResponse,
                        };
                        if matches!(
                            error,
                            ProviderError::RateLimited
                                | ProviderError::Upstream
                                | ProviderError::Timeout
                        ) && attempt < self.max_retries
                        {
                            tokio::time::sleep(Self::backoff(attempt)).await;
                            attempt += 1;
                            continue;
                        }
                        return Err(error);
                    }
                    Err(err) => {
                        let error = if err.is_timeout() {
                            ProviderError::Timeout
                        } else {
                            ProviderError::Upstream
                        };
                        if matches!(
                            error,
                            ProviderError::RateLimited
                                | ProviderError::Upstream
                                | ProviderError::Timeout
                        ) && attempt < self.max_retries
                        {
                            tokio::time::sleep(Self::backoff(attempt)).await;
                            attempt += 1;
                            continue;
                        }
                        return Err(error);
                    }
                }
            };

            let body: EmbeddingResponse = response
                .json()
                .await
                .map_err(|_| ProviderError::InvalidResponse)?;

            if body.data.len() != batch.len() {
                return Err(ProviderError::InvalidResponse);
            }
            for item in body.data {
                if item.embedding.len() != self.dimensions {
                    return Err(ProviderError::DimensionMismatch);
                }
                vectors.push(item.embedding);
            }
        }
        Ok(vectors)
    }
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
}

impl Serialize for ChatMessage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("ChatMessage", 2)?;
        state.serialize_field("role", &self.role)?;
        state.serialize_field("content", &self.content)?;
        state.end()
    }
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessageResponse,
}

#[derive(Deserialize)]
struct ChatMessageResponse {
    content: Option<String>,
}

#[async_trait]
impl ChatProvider for OpenAiCompatibleClient {
    async fn complete(&self, messages: &[ChatMessage]) -> Result<String, ProviderError> {
        if !self.chat_ready() {
            return Err(ProviderError::NotConfigured);
        }
        let api_key = self.resolve_key().await?;

        let request = ChatRequest {
            model: &self.chat_model,
            messages,
        };

        let mut attempt = 0u32;
        let response = loop {
            let result = self
                .http
                .post(self.endpoint("chat/completions"))
                .bearer_auth(&api_key)
                .json(&request)
                .send()
                .await;

            match result {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        break response;
                    }
                    let error = match status.as_u16() {
                        401 | 403 => ProviderError::Unauthorized,
                        429 => ProviderError::RateLimited,
                        500..=599 => ProviderError::Upstream,
                        _ => ProviderError::InvalidResponse,
                    };
                    if matches!(
                        error,
                        ProviderError::RateLimited
                            | ProviderError::Upstream
                            | ProviderError::Timeout
                    ) && attempt < self.max_retries
                    {
                        tokio::time::sleep(Self::backoff(attempt)).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(error);
                }
                Err(err) => {
                    let error = if err.is_timeout() {
                        ProviderError::Timeout
                    } else {
                        ProviderError::Upstream
                    };
                    if attempt < self.max_retries {
                        tokio::time::sleep(Self::backoff(attempt)).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(error);
                }
            }
        };

        let body: ChatResponse = response
            .json()
            .await
            .map_err(|_| ProviderError::InvalidResponse)?;
        body.choices
            .into_iter()
            .next()
            .and_then(|choice| choice.message.content)
            .ok_or(ProviderError::InvalidResponse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn config(pairs: &[(&str, &str)]) -> AppConfig {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        AppConfig::from_vars(|key| map.get(key).cloned()).expect("config")
    }

    #[tokio::test]
    async fn missing_configuration_returns_not_configured_without_network() {
        let client = OpenAiCompatibleClient::from_config(
            &config(&[("DATABASE_URL", "postgres://demo:demo@127.0.0.1:59999/demo")]),
            None,
        );
        assert_eq!(
            client.embed(&["hello".to_string()]).await,
            Err(ProviderError::NotConfigured)
        );
        assert_eq!(
            client
                .complete(&[ChatMessage {
                    role: "user".into(),
                    content: "hi".into()
                }])
                .await,
            Err(ProviderError::NotConfigured)
        );
    }

    #[test]
    fn debug_output_redacts_api_key() {
        let client = OpenAiCompatibleClient::from_config(
            &config(&[
                ("DATABASE_URL", "postgres://demo:demo@127.0.0.1:59999/demo"),
                ("AI_API_KEY", "sk-secret-value"),
            ]),
            None,
        );
        let rendered = format!("{client:?}");
        assert!(!rendered.contains("sk-secret-value"));
        assert!(rendered.contains("<redacted>"));
    }
}

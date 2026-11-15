//! Python AI 服务的 HTTP 客户端（SSE 消费）。
//!
//! 职责边界：只做"发请求 + 解析事件流 + 汇总本轮结果"，不碰数据库、不构造 HTTP 响应。
//! Rust 是代理与记账员：token 逐块转给前端，`done` 时由上层落库（见 `application::assistant`）。

use std::time::Duration;

use futures_util::StreamExt;
use serde_json::Value;
use tokio::sync::mpsc;

use crate::config::AppConfig;

/// 转发给前端的增量帧（收尾帧由 API 层组装，因为需要数据库生成的 message id）。
pub enum TurnFrame {
    /// 回答文本增量。
    Chunk(String),
    /// 执行轨迹帧：`kind` 为 meta / node / citation，原样透传给浏览器。
    Trace { kind: &'static str, payload: Value },
}

/// 一轮对话的汇总结果。
#[derive(Debug, Default)]
pub struct TurnOutcome {
    pub content: String,
    pub citations: Value,
    pub node_stats: Value,
    pub intent: String,
    pub total_tokens: i32,
    /// 回答由哪个供应商/模型产出（Python 在 meta 帧上报，见 `Settings::model_badge`）。
    pub model: Option<Value>,
    /// `None` 表示正常结束；`Some((code, message))` 表示上游失败。
    pub error: Option<(String, String)>,
}

/// AI 服务返回的受控失败。
///
/// `code` 是机器可读原因（如 `SCANNED_PDF` / `LEGACY_DOC` / `LEGACY`），
/// 前端据此给出针对性引导（换格式 / 粘贴文本 / 重试），而不是统一"解析失败"。
#[derive(Debug, Clone)]
pub struct AiCallError {
    pub code: String,
    pub message: String,
}

impl AiCallError {
    fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for AiCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// AI 服务客户端。
#[derive(Clone)]
pub struct AiServiceClient {
    base_url: String,
    token: String,
    http: reqwest::Client,
    timeout_seconds: u64,
}

impl AiServiceClient {
    pub fn new(config: &AppConfig) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            base_url: config.ai_service_url.trim_end_matches('/').to_string(),
            token: config.internal_token.clone(),
            http,
            timeout_seconds: config.ai_service_timeout_seconds,
        }
    }

    pub fn configured(&self) -> bool {
        !self.base_url.is_empty()
    }

    /// 探活：`GET {base}/health`。用于管理端展示内网通道是否可达（不参与业务判定）。
    pub async fn health(&self) -> Result<Value, String> {
        if !self.configured() {
            return Err("未配置 AI_SERVICE_URL".to_string());
        }
        let url = format!("{}/health", self.base_url);
        let response = self
            .http
            .get(&url)
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .map_err(|err| format!("请求 AI 服务失败：{err}"))?;
        if !response.status().is_success() {
            return Err(format!("AI 服务返回 {}", response.status()));
        }
        response
            .json::<Value>()
            .await
            .map_err(|err| format!("AI 服务响应解析失败：{err}"))
    }

    /// 通知 AI 服务清空运行时密钥缓存：管理端改完 key 后调用，让 Python 侧立刻切换。
    ///
    /// best-effort：AI 服务没起来或超时都不算业务失败（它自己有 TTL 兜底）。
    pub async fn invalidate_keys(&self) -> Result<(), String> {
        if !self.configured() {
            return Ok(());
        }
        let url = format!("{}/internal/keys/invalidate", self.base_url);
        let response = self
            .http
            .post(&url)
            .header("X-Internal-Token", &self.token)
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .map_err(|err| format!("通知 AI 服务失败：{err}"))?;
        if !response.status().is_success() {
            return Err(format!("AI 服务返回 {}", response.status()));
        }
        Ok(())
    }

    /// 生成升学规划（非流式）：调用 ai-service `/internal/plan`，返回 `{title, content}`。
    ///
    /// 与 `stream_turn` 不同，这里向上返回 `Err`：生成失败时调用方应显式 503，
    /// 不能给用户一个空规划。
    pub async fn generate_plan(&self, payload: &Value) -> Result<Value, String> {
        if !self.configured() {
            return Err("未配置 AI_SERVICE_URL".to_string());
        }
        let url = format!("{}/internal/plan", self.base_url);
        let timeout = Duration::from_secs(self.timeout_seconds.max(90));
        let response = self
            .http
            .post(&url)
            .header("X-Internal-Token", &self.token)
            .json(payload)
            .timeout(timeout)
            .send()
            .await
            .map_err(|err| format!("请求 AI 服务失败：{err}"))?;
        let status = response.status();
        let body: Value = response
            .json()
            .await
            .map_err(|err| format!("AI 服务响应解析失败：{err}"))?;
        if !status.is_success() {
            let message = body
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("上游服务错误");
            return Err(format!("AI 服务返回 {status}：{message}"));
        }
        // `/internal/plan` 返回裸 JSON（无 data 包络），取 data 字段；缺省时整体即结果
        match body.get("data") {
            Some(v) if !v.is_null() => Ok(v.clone()),
            _ => Ok(body),
        }
    }

    /// 简历文件解析（非流式）：ai-service `/internal/resume/parse`。
    ///
    /// 传入原始文件字节（PDF / Word），由 Python 侧抽取文本（扫描件走视觉 OCR）
    /// 并交给 LLM 结构化；失败返回带 `code` 的错误，调用方决定降级与提示文案。
    pub async fn parse_resume(&self, file_name: &str, bytes: &[u8]) -> Result<Value, AiCallError> {
        if !self.configured() {
            return Err(AiCallError::new("NOT_CONFIGURED", "未配置 AI_SERVICE_URL"));
        }
        use base64::Engine as _;
        let payload = serde_json::json!({
            "file_name": file_name,
            "content_b64": base64::engine::general_purpose::STANDARD.encode(bytes),
        });
        self.post_internal("/internal/resume/parse", &payload, 180)
            .await
    }

    /// 简历诊断与优化建议（非流式）：ai-service `/internal/resume/advise`。
    ///
    /// 传入当前 `sections`，返回 `{score, summary, suggestions, optimized_sections}`。
    pub async fn advise_resume(&self, sections: &Value) -> Result<Value, String> {
        if !self.configured() {
            return Err("未配置 AI_SERVICE_URL".to_string());
        }
        let payload = serde_json::json!({ "sections": sections });
        self.post_internal("/internal/resume/advise", &payload, 120)
            .await
            .map_err(|err| err.message)
    }

    /// 霍兰德测评的 AI 深度解读（非流式）：ai-service `/internal/assessment/report`。
    ///
    /// 入参 `{scores, code, major, grade, goal}`，返回画像 / 优势 / 匹配岗位与匹配度等。
    /// 模型耗时明显长于普通问答，超时给到 120s。
    pub async fn assessment_report(&self, payload: &Value) -> Result<Value, String> {
        if !self.configured() {
            return Err("未配置 AI_SERVICE_URL".to_string());
        }
        self.post_internal("/internal/assessment/report", payload, 120)
            .await
            .map_err(|err| err.message)
    }

    /// 分析报告的 llm 引擎（非流式）：ai-service `/internal/report/generate`。
    ///
    /// 入参是 Rust 侧聚合好的 `metrics`（prompt 唯一数据来源），返回 `{summary, content}`。
    /// 未配置密钥 / 超时 / 输出异常都返回 `Err`，由 `ReportService` 降级为 rule 模板。
    pub async fn generate_report(&self, payload: &Value) -> Result<Value, String> {
        if !self.configured() {
            return Err("未配置 AI_SERVICE_URL".to_string());
        }
        self.post_internal("/internal/report/generate", payload, 120)
            .await
            .map_err(|err| err.message)
    }

    /// 首页候选问题推荐（非流式）：ai-service `/internal/suggestions`。
    ///
    /// LLM 生成个性化问题；失败（未配置 / 模型故障）返回 `Err`，
    /// 由调用方回落到本地模板池——推荐是锦上添花，不能阻塞空态页。
    pub async fn generate_suggestions(&self, payload: &Value) -> Result<Value, String> {
        if !self.configured() {
            return Err("未配置 AI_SERVICE_URL".to_string());
        }
        let value = self
            .post_internal("/internal/suggestions", payload, 30)
            .await
            .map_err(|err| err.message)?;
        Ok(value)
    }

    /// 内网非流式调用公共路径：带令牌、超时下限、裸 JSON 解包。
    async fn post_internal(
        &self,
        path: &str,
        payload: &Value,
        min_timeout: u64,
    ) -> Result<Value, AiCallError> {
        let url = format!("{}{}", self.base_url, path);
        let timeout = Duration::from_secs(self.timeout_seconds.max(min_timeout));
        let response = self
            .http
            .post(&url)
            .header("X-Internal-Token", &self.token)
            .json(payload)
            .timeout(timeout)
            .send()
            .await
            .map_err(|err| AiCallError::new("TRANSPORT", format!("请求 AI 服务失败：{err}")))?;
        let status = response.status();
        let body: Value = response.json().await.map_err(|err| {
            AiCallError::new("BAD_RESPONSE", format!("AI 服务响应解析失败：{err}"))
        })?;
        if !status.is_success() {
            let message = body
                .get("message")
                .or_else(|| body.get("detail"))
                .and_then(Value::as_str)
                .unwrap_or("上游服务错误");
            // 422 的抽取类错误带 code（扫描件 / 老 .doc / 损坏文件），原样透传
            let code = body
                .get("code")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| {
                    if status.as_u16() == 503 {
                        "AI_UNAVAILABLE".to_string()
                    } else {
                        "UPSTREAM_ERROR".to_string()
                    }
                });
            return Err(AiCallError::new(code, message.to_string()));
        }
        match body.get("data") {
            Some(v) if !v.is_null() => Ok(v.clone()),
            _ => Ok(body),
        }
    }

    /// 运行一轮对话：逐块把增量文本发到 `frames`，返回汇总结果。
    ///
    /// 任何网络/协议错误都收敛成 `TurnOutcome.error`，**不向上返回 Err**，
    /// 保证调用方永远能给出一个可读收尾（不会让前端卡在 loading）。
    pub async fn stream_turn(
        &self,
        payload: Value,
        frames: &mpsc::Sender<TurnFrame>,
    ) -> TurnOutcome {
        let mut outcome = TurnOutcome {
            citations: Value::Array(Vec::new()),
            node_stats: Value::Array(Vec::new()),
            ..TurnOutcome::default()
        };
        if !self.configured() {
            outcome.error = Some(("NOT_CONFIGURED".into(), "未配置 AI_SERVICE_URL".into()));
            return outcome;
        }

        let url = format!("{}/internal/chat/stream", self.base_url);
        let request = self
            .http
            .post(&url)
            .header("X-Internal-Token", &self.token)
            .header("Accept", "text/event-stream")
            .json(&payload)
            .timeout(Duration::from_secs(self.timeout_seconds))
            .send()
            .await;

        let response = match request {
            Ok(response) => response,
            Err(err) => {
                tracing::warn!(error = %err, "ai service request failed");
                outcome.error = Some(("SERVICE_UNREACHABLE".into(), "无法连接 AI 服务".into()));
                return outcome;
            }
        };

        if !response.status().is_success() {
            let status = response.status().as_u16();
            tracing::warn!(status, "ai service returned non-success");
            outcome.error = Some((
                if status == 401 {
                    "SERVICE_UNAUTHORIZED".into()
                } else {
                    "SERVICE_ERROR".into()
                },
                format!("AI 服务返回状态 {status}"),
            ));
            return outcome;
        }

        let mut stream = response.bytes_stream();
        let mut buffer = String::new();
        let mut event = String::new();
        let mut data = String::new();
        let mut nodes: Vec<Value> = Vec::new();

        while let Some(chunk) = stream.next().await {
            let bytes = match chunk {
                Ok(bytes) => bytes,
                Err(err) => {
                    tracing::warn!(error = %err, "ai stream interrupted");
                    outcome.error = Some(("STREAM_INTERRUPTED".into(), "事件流中断".into()));
                    break;
                }
            };
            buffer.push_str(&String::from_utf8_lossy(&bytes));

            while let Some(index) = buffer.find('\n') {
                let raw = buffer[..index].trim_end_matches('\r').to_string();
                buffer.drain(..=index);

                if raw.is_empty() {
                    if !event.is_empty() {
                        apply_event(&mut outcome, &mut nodes, &event, &data, frames).await;
                        event.clear();
                        data.clear();
                    }
                    continue;
                }
                if raw.starts_with(':') {
                    continue; // SSE 注释/心跳
                }
                if let Some(rest) = raw.strip_prefix("event:") {
                    event = rest.trim().to_string();
                } else if let Some(rest) = raw.strip_prefix("data:") {
                    data.push_str(rest.trim());
                }
            }

            if outcome.error.is_some() {
                break;
            }
        }

        // 收尾：把已收集的节点写入 node_stats
        outcome.node_stats = Value::Array(nodes);
        if outcome.content.is_empty() && outcome.error.is_none() {
            outcome.error = Some(("EMPTY_ANSWER".into(), "模型没有返回内容".into()));
        }
        outcome
    }
}

async fn apply_event(
    outcome: &mut TurnOutcome,
    nodes: &mut Vec<Value>,
    event: &str,
    data: &str,
    frames: &mpsc::Sender<TurnFrame>,
) {
    let payload: Value = serde_json::from_str(data).unwrap_or(Value::Null);
    match event {
        "meta" => {
            if let Some(intent) = payload.get("intent").and_then(Value::as_str) {
                outcome.intent = intent.to_string();
            }
            if let Some(model) = payload.get("model").filter(|item| item.is_object()) {
                outcome.model = Some(model.clone());
            }
            // meta 帧也透传：前端用它标记"执行中"开始与意图归属
            let _ = frames
                .send(TurnFrame::Trace {
                    kind: "meta",
                    payload: payload.clone(),
                })
                .await;
        }
        "node" => {
            // 轨迹边跑边转发：前端执行过程卡片逐节点点亮；同时累积进 node_stats 落 agent_runs
            let _ = frames
                .send(TurnFrame::Trace {
                    kind: "node",
                    payload: payload.clone(),
                })
                .await;
            nodes.push(payload);
        }
        "citation" => {
            // 引用（含相似度分数）即时下发：前端"向量推演"面板实时补条目
            let _ = frames
                .send(TurnFrame::Trace {
                    kind: "citation",
                    payload: payload.clone(),
                })
                .await;
            if let Value::Array(items) = &mut outcome.citations {
                items.push(payload);
            }
        }
        "token" => {
            if let Some(text) = payload.get("text").and_then(Value::as_str) {
                outcome.content.push_str(text);
                if frames
                    .send(TurnFrame::Chunk(text.to_string()))
                    .await
                    .is_err()
                {
                    // 前端断开：停止后续处理（调用方仍会落库已生成内容）
                    outcome.error = Some(("CLIENT_CLOSED".into(), "客户端已断开".into()));
                }
            }
        }
        "done" => {
            if let Some(model) = payload.get("model").filter(|item| item.is_object()) {
                outcome.model = Some(model.clone());
            }
            if let Some(content) = payload.get("content").and_then(Value::as_str)
                && !content.is_empty()
            {
                outcome.content = content.to_string();
            }
            if let Some(intent) = payload.get("intent").and_then(Value::as_str) {
                outcome.intent = intent.to_string();
            }
            if let Some(total) = payload
                .get("usage")
                .and_then(|usage| usage.get("total_tokens"))
                .and_then(Value::as_i64)
            {
                outcome.total_tokens = total as i32;
            }
        }
        "error" => {
            let code = payload
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("UPSTREAM")
                .to_string();
            let message = payload
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("AI 生成失败")
                .to_string();
            outcome.error = Some((code, message));
        }
        _ => {}
    }
}

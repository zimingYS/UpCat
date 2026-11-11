//! 供应商余额查询（真实 HTTP）。
//!
//! 现状（2026-11 实测）：
//! - **DeepSeek**：`GET {base}/user/balance` 可查，返回
//!   `{"is_available":true,"balance_infos":[{"currency":"CNY","total_balance":"4.81",...}]}`。
//! - **硅基流动**：`GET /v1/user/info` 已下线（返回 `code:20092`），无公开余额接口。
//! - **OpenAI**：`/dashboard/billing/*` 只认浏览器 session key，API key 查不了。
//!
//! 所以这里只对确实能查的供应商发请求，其余一律返回 `Unsupported` 并把原因带给前端，
//! 避免把"查不到"显示成"余额 0 元"。

use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use crate::config::AppConfig;
use crate::domain::api_key::{BalanceProbe, ProbeError};

/// 基于 OpenAi 兼容供应商的余额查询实现。
#[derive(Clone)]
pub struct ProviderBalanceProbe {
    llm_base_url: String,
    ai_base_url: String,
    http: reqwest::Client,
}

impl ProviderBalanceProbe {
    pub fn from_config(config: &AppConfig) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(12))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            llm_base_url: config.llm_base_url.clone(),
            ai_base_url: config.ai_base_url.clone(),
            http,
        }
    }

    /// DeepSeek 余额接口：`{base}/user/balance`（base 不含 `/v1`）。
    async fn deepseek(&self, full_key: &str) -> Result<f64, ProbeError> {
        let base = self.deepseek_base();
        let url = format!("{base}/user/balance");
        let response = self
            .http
            .get(&url)
            .header("Authorization", format!("Bearer {full_key}"))
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|err| ProbeError::Upstream(format!("连接 DeepSeek 失败：{err}")))?;

        let status = response.status();
        if matches!(status.as_u16(), 401 | 403) {
            return Err(ProbeError::Unauthorized(
                "DeepSeek 返回 401：密钥无效或已被删除，请重新填写".to_string(),
            ));
        }
        if !status.is_success() {
            return Err(ProbeError::Upstream(format!(
                "DeepSeek 余额接口返回 {status}"
            )));
        }
        let body: Value = response
            .json()
            .await
            .map_err(|err| ProbeError::Upstream(format!("DeepSeek 响应解析失败：{err}")))?;
        parse_deepseek_balance(&body)
    }

    /// 取 DeepSeek 的站点根地址（配置里通常带 `/v1`，余额接口在根上）。
    fn deepseek_base(&self) -> String {
        let candidate = [&self.llm_base_url, &self.ai_base_url]
            .into_iter()
            .map(|u| u.trim().trim_end_matches('/'))
            .find(|u| u.to_lowercase().contains("deepseek"))
            .unwrap_or("https://api.deepseek.com")
            .to_string();
        candidate
            .strip_suffix("/v1")
            .map(str::to_string)
            .unwrap_or(candidate)
    }
}

/// 从 DeepSeek 余额响应中取 CNY（缺省取第一条）总余额。
pub fn parse_deepseek_balance(body: &Value) -> Result<f64, ProbeError> {
    let infos = body
        .get("balance_infos")
        .and_then(Value::as_array)
        .ok_or_else(|| ProbeError::Upstream("DeepSeek 余额响应缺少 balance_infos".to_string()))?;
    let picked = infos
        .iter()
        .find(|i| {
            i.get("currency")
                .and_then(Value::as_str)
                .is_some_and(|c| c.eq_ignore_ascii_case("CNY"))
        })
        .or_else(|| infos.first())
        .ok_or_else(|| ProbeError::Upstream("DeepSeek 余额列表为空".to_string()))?;

    // 供应商把金额作为字符串返回（"4.81"），也兼容数字形态。
    let total = picked.get("total_balance").and_then(|v| {
        v.as_f64().or_else(|| {
            v.as_str()
                .and_then(|s| s.trim().parse::<f64>().ok())
        })
    });
    total.ok_or_else(|| ProbeError::Upstream("DeepSeek 余额字段格式异常".to_string()))
}

#[async_trait]
impl BalanceProbe for ProviderBalanceProbe {
    async fn fetch(&self, provider: &str, full_key: &str) -> Result<f64, ProbeError> {
        let name = provider.trim();
        if full_key.trim().is_empty() {
            return Err(ProbeError::Unauthorized(
                "该记录没有可用密钥，请重新填写".to_string(),
            ));
        }
        let lower = name.to_lowercase();
        if lower.contains("deepseek") {
            return self.deepseek(full_key.trim()).await;
        }
        if lower.contains("siliconflow") || name.contains("硅基") {
            return Err(ProbeError::Unsupported(
                "硅基流动已下线余额查询接口（/v1/user/info 返回 20092），请到 cloud.siliconflow.cn 控制台查看"
                    .to_string(),
            ));
        }
        Err(ProbeError::Unsupported(format!(
            "「{name}」没有公开的余额查询接口，请到供应商控制台查看"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_prefers_cny_balance() {
        let body = json!({
            "is_available": true,
            "balance_infos": [
                {"currency": "USD", "total_balance": "1.00"},
                {"currency": "CNY", "total_balance": "4.81"}
            ]
        });
        assert_eq!(parse_deepseek_balance(&body).unwrap(), 4.81);
    }

    #[test]
    fn parse_accepts_numeric_total() {
        let body = json!({"balance_infos": [{"currency": "CNY", "total_balance": 12.5}]});
        assert_eq!(parse_deepseek_balance(&body).unwrap(), 12.5);
    }

    #[test]
    fn parse_rejects_missing_fields() {
        assert!(parse_deepseek_balance(&json!({"is_available": true})).is_err());
        assert!(parse_deepseek_balance(&json!({"balance_infos": []})).is_err());
    }

    #[test]
    fn base_url_strips_v1() {
        let config = AppConfig::from_vars(|key| match key {
            "DATABASE_URL" => Some("postgres://demo:demo@127.0.0.1:5432/demo".to_string()),
            "LLM_BASE_URL" => Some("https://api.deepseek.com/v1".to_string()),
            _ => None,
        })
        .expect("config");
        let probe = ProviderBalanceProbe::from_config(&config);
        assert_eq!(probe.deepseek_base(), "https://api.deepseek.com");
    }
}

"""AI 服务配置。

所有值来自环境变量，**不在代码里写死任何密钥**。
`LLM_API_KEY` 兼容 `DEEPSEEK_API_KEY`，便于本地直接 `export DEEPSEEK_API_KEY=...`。
"""

from __future__ import annotations

import os
from dataclasses import dataclass


def _env(*names: str, default: str = "") -> str:
    """按顺序取第一个非空环境变量。"""
    for name in names:
        value = os.getenv(name)
        if value and value.strip():
            return value.strip()
    return default


# 域名片段 → 供应商展示名。只用于前端"聊天尾巴"的一句话标识，
# 未收录的网关回退成 host，绝不猜测成别家。
_PROVIDER_HINTS: tuple[tuple[str, str], ...] = (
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
)


def provider_label(base_url: str) -> str:
    """从 OpenAI 兼容地址推导供应商名；无法识别时回退为域名本身。"""
    host = base_url.split("://")[-1].split("/")[0].split(":")[0].lower()
    for fragment, label in _PROVIDER_HINTS:
        if fragment in host:
            return label
    return host or "未知供应商"


@dataclass(frozen=True)
class Settings:
    host: str
    port: int
    # ---- 模型（OpenAI 兼容）----
    llm_base_url: str
    llm_api_key: str
    llm_model: str
    llm_timeout: float
    llm_max_tokens: int
    # ---- 内网互信 ----
    internal_token: str
    rag_url: str
    rag_timeout: float
    rag_limit: int
    # ---- 会话 ----
    history_limit: int
    max_input_chars: int

    @property
    def llm_configured(self) -> bool:
        return bool(self.llm_base_url and self.llm_api_key and self.llm_model)

    @property
    def llm_provider(self) -> str:
        """供应商展示名（DeepSeek / 硅基流动 / …），供前端"聊天尾巴"使用。"""
        return provider_label(self.llm_base_url)

    @property
    def model_badge(self) -> dict[str, str]:
        """本轮回答的模型来源，随 meta / done 帧下发。"""
        return {
            "provider": self.llm_provider,
            "name": self.llm_model,
            "host": self.llm_base_url.split("://")[-1].split("/")[0],
        }

    @property
    def rag_configured(self) -> bool:
        return bool(self.rag_url and self.internal_token)

    @classmethod
    def from_env(cls) -> "Settings":
        return cls(
            host=_env("AI_SERVICE_HOST", default="0.0.0.0"),
            port=int(_env("AI_SERVICE_PORT", default="8000")),
            llm_base_url=_env("LLM_BASE_URL", "AI_BASE_URL", default="https://api.deepseek.com/v1").rstrip("/"),
            llm_api_key=_env("LLM_API_KEY", "DEEPSEEK_API_KEY", "AI_API_KEY"),
            llm_model=_env("LLM_MODEL", "AI_CHAT_MODEL", default="deepseek-chat"),
            llm_timeout=float(_env("LLM_TIMEOUT_SECONDS", default="60")),
            llm_max_tokens=int(_env("LLM_MAX_TOKENS", default="1024")),
            internal_token=_env("INTERNAL_TOKEN"),
            # 工具回调走 Rust 内网接口：Python 不直连数据库（分工铁律）
            rag_url=_env("RAG_URL", default="http://backend:8080/api/v1/internal/tools/rag"),
            rag_timeout=float(_env("RAG_TIMEOUT_SECONDS", default="4")),
            rag_limit=int(_env("RAG_LIMIT", default="5")),
            history_limit=int(_env("CHAT_HISTORY_LIMIT", default="8")),
            max_input_chars=int(_env("CHAT_MAX_INPUT_CHARS", default="2000")),
        )

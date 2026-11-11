"""AI 服务配置。

所有值来自环境变量，**不在代码里写死任何密钥**。
`LLM_API_KEY` 兼容 `DEEPSEEK_API_KEY`，便于本地直接 `export DEEPSEEK_API_KEY=...`。
"""

from __future__ import annotations

import os
from dataclasses import dataclass

from . import keys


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
    # ---- 视觉模型（仅用于扫描件 OCR，可关闭）----
    vlm_base_url: str
    vlm_api_key: str
    vlm_model: str
    # ---- 内网互信 ----
    internal_token: str
    rag_url: str
    rag_timeout: float
    rag_limit: int
    # 院校库内网检索（分数线/位次/层次对比类问题触发）
    schools_url: str
    school_limit: int
    # ---- 联网搜索（API 优先 + 抓取兜底）----
    web_search_enabled: bool
    web_search_timeout: float
    web_search_limit: int
    # auto = API 优先、不足再抓取；doubao = 只用 API；scrape = 只用抓取
    web_search_provider: str
    # 豆包搜索（火山引擎）：密钥优先取管理端，环境变量仅作冷启动兜底
    doubao_search_api_key: str
    doubao_search_url: str
    # 管理端密钥内网接口（Python 不直连数据库）
    api_key_url: str
    # 管理端提示词库内网接口（system prompt 片段，60s 缓存）
    prompts_url: str
    # ---- 会话 ----
    history_limit: int
    max_input_chars: int

    @property
    def llm_configured(self) -> bool:
        """对话是否可用：地址+模型必须有，密钥可以是环境变量或管理端给的。

        管理端那把 key 只有运行时才解析得到，所以启动时会 `keys.warm()` 预热一次；
        预热后这里就能反映真实状态，而不是"env 没填就报未配置"。
        """
        if not (self.llm_base_url and self.llm_model):
            return False
        if self.llm_api_key:
            return True
        cached = keys.cached("llm")
        return bool(cached)

    @property
    def llm_provider(self) -> str:
        """供应商展示名（DeepSeek / 硅基流动 / …），供前端"聊天尾巴"使用。"""
        return provider_label(self.llm_base_url)

    @property
    def vision_configured(self) -> bool:
        """扫描件 OCR 是否可用：三者齐全才启用，缺一个就降级为提示（不影响正常简历）。"""
        return bool(self.vlm_base_url and self.vlm_api_key and self.vlm_model)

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

    @property
    def schools_configured(self) -> bool:
        return bool(self.schools_url and self.internal_token)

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
            # 视觉模型：仅用于扫描件 OCR。base/key 缺省复用 embedding 那套（硅基流动），
            # 模型名留空即为关闭——DeepSeek 无视觉能力，不能直接拿 LLM_* 顶上。
            vlm_base_url=_env("VLM_BASE_URL", "AI_BASE_URL", default="https://api.siliconflow.cn/v1").rstrip("/"),
            vlm_api_key=_env("VLM_API_KEY", "AI_API_KEY"),
            vlm_model=_env("VLM_MODEL"),
            internal_token=_env("INTERNAL_TOKEN"),
            # 工具回调走 Rust 内网接口：Python 不直连数据库（分工铁律）
            rag_url=_env("RAG_URL", default="http://backend:8080/api/v1/internal/tools/rag"),
            rag_timeout=float(_env("RAG_TIMEOUT_SECONDS", default="4")),
            rag_limit=int(_env("RAG_LIMIT", default="5")),
            schools_url=_env("SCHOOLS_URL", default="http://backend:8080/api/v1/internal/tools/schools"),
            school_limit=int(_env("SCHOOL_LIMIT", default="5")),
            web_search_enabled=_env("WEB_SEARCH_ENABLED", default="true").lower()
            not in ("0", "false", "off", "no"),
            web_search_timeout=float(_env("WEB_SEARCH_TIMEOUT_SECONDS", default="6")),
            web_search_limit=int(_env("WEB_SEARCH_LIMIT", default="4")),
            web_search_provider=_env("WEB_SEARCH_PROVIDER", default="auto").lower(),
            doubao_search_api_key=_env("DOUBAO_SEARCH_API_KEY"),
            doubao_search_url=_env(
                "DOUBAO_SEARCH_URL", default="https://open.feedcoopapi.com/search_api/web_search"
            ),
            api_key_url=_env(
                "API_KEY_URL",
                "SEARCH_KEY_URL",
                default="http://backend:8080/api/v1/internal/tools/api-key",
            ),
            prompts_url=_env(
                "PROMPTS_URL",
                default="http://backend:8080/api/v1/internal/tools/prompts",
            ),
            history_limit=int(_env("CHAT_HISTORY_LIMIT", default="8")),
            max_input_chars=int(_env("CHAT_MAX_INPUT_CHARS", default="2000")),
        )

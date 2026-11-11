"""离线自测：模型来源标注（聊天尾巴）的供应商推导。

运行：`python -m unittest discover -s tests -v`（工作目录 ai-service/）
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from app.config import Settings, provider_label  # noqa: E402


def build(base_url: str, model: str = "deepseek-chat") -> Settings:
    return Settings(
        host="127.0.0.1",
        port=8000,
        llm_base_url=base_url,
        llm_api_key="test-key",
        llm_model=model,
        llm_timeout=30,
        llm_max_tokens=512,
        vlm_base_url="",
        vlm_api_key="",
        vlm_model="",
        internal_token="test-token",
        rag_url="http://backend:8080/api/v1/internal/tools/rag",
        rag_timeout=4,
        rag_limit=5,
        schools_url="",
        school_limit=5,
        web_search_enabled=False,
        web_search_timeout=6,
        web_search_limit=4,
        web_search_provider="scrape",
        doubao_search_api_key="",
        doubao_search_url="https://open.feedcoopapi.com/search_api/web_search",
        api_key_url="",
        prompts_url="",
        history_limit=8,
        max_input_chars=2000,
    )


class ProviderLabelTest(unittest.TestCase):
    def test_known_hosts_map_to_display_names(self) -> None:
        self.assertEqual(provider_label("https://api.deepseek.com/v1"), "DeepSeek")
        self.assertEqual(provider_label("https://api.siliconflow.cn/v1"), "硅基流动")
        self.assertEqual(provider_label("https://dashscope.aliyuncs.com/compatible-mode/v1"), "阿里云百炼")

    def test_unknown_host_falls_back_to_host_itself(self) -> None:
        self.assertEqual(provider_label("https://llm.example.com/v1"), "llm.example.com")
        self.assertEqual(provider_label("http://127.0.0.1:8000/v1"), "127.0.0.1")
        self.assertEqual(provider_label(""), "未知供应商")

    def test_model_badge_carries_provider_model_and_host(self) -> None:
        badge = build("https://api.deepseek.com/v1").model_badge
        self.assertEqual(badge["provider"], "DeepSeek")
        self.assertEqual(badge["name"], "deepseek-chat")
        self.assertEqual(badge["host"], "api.deepseek.com")

    def test_model_badge_follows_siliconflow_config(self) -> None:
        badge = build("https://api.siliconflow.cn/v1", "deepseek-ai/DeepSeek-V3").model_badge
        self.assertEqual(badge["provider"], "硅基流动")
        self.assertEqual(badge["name"], "deepseek-ai/DeepSeek-V3")


if __name__ == "__main__":
    unittest.main()

"""离线自测：`/internal/suggestions`（首页候选问题推荐）。

两个必须守住的行为：
1. 模型未配置时回受控 503（Rust 侧据此回落模板池，空态页不能白屏）；
2. 模型偶发超出条数 / 重复 / 空串时，接口要自行去重裁剪，不把脏数据交给调用方。
"""

from __future__ import annotations

import sys
import unittest
from dataclasses import replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from starlette.testclient import TestClient  # noqa: E402

import app.main as main  # noqa: E402


class SuggestionsNotConfiguredTest(unittest.TestCase):
    def setUp(self) -> None:
        self._original = main.settings
        main.settings = replace(
            main.settings,
            llm_base_url="",
            llm_api_key="",
            llm_model="",
            internal_token="",
        )

    def tearDown(self) -> None:
        main.settings = self._original

    def test_returns_503_with_controlled_code(self) -> None:
        with TestClient(main.app) as client:
            response = client.post(
                "/internal/suggestions",
                json={"profile": {"major": "软件工程"}, "recent_questions": [], "count": 8},
            )
        self.assertEqual(response.status_code, 503)
        self.assertEqual(response.json().get("code"), "NOT_CONFIGURED")


class SuggestionsSanitizeTest(unittest.TestCase):
    """用假的 `stream_chat` 替换模型调用，验证去重/裁剪逻辑。"""

    def setUp(self) -> None:
        self._original_settings = main.settings
        self._original_stream = main.stream_chat
        main.settings = replace(main.settings, internal_token="")

        raw = (
            '{"items": ["软件工程考研哪些 211 性价比高", '
            '"软件工程考研哪些 211 性价比高",  '
            '"", "帮我看看适合投哪些在招岗位", '
            '"2026 年考研报名有什么新政策", '
            '"帮我制定一份考研复习规划", '
            '"zzz 超长条目用于验证裁剪逻辑是否按 60 字符截断而不会整条丢弃"]}'
        )

        async def fake_stream(*_args, **_kwargs):
            yield raw

        main.stream_chat = fake_stream

    def tearDown(self) -> None:
        main.settings = self._original_settings
        main.stream_chat = self._original_stream

    def test_dedupes_and_truncates(self) -> None:
        with TestClient(main.app) as client:
            response = client.post(
                "/internal/suggestions",
                json={"profile": {}, "recent_questions": [], "count": 8},
            )
        self.assertEqual(response.status_code, 200)
        items = response.json().get("items") or []
        # 空串与重复项被剔除：6 条原始有效条目 → 5 条
        self.assertEqual(len(items), 5)
        self.assertEqual(len(set(items)), len(items))
        self.assertTrue(all(item.strip() for item in items))
        self.assertTrue(all(len(item) <= 60 for item in items))


if __name__ == "__main__":
    unittest.main()

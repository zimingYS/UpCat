"""离线自测：/internal/plan 在模型未配置时回受控 503，而不是 500 堆栈。

覆盖 2026-11-09 的线上事故：密钥为空时 `stream_chat` 抛 `LlmError`，
`generate_plan` 原先没有捕获，FastAPI 直接回 500 + Python 堆栈；
修复后应回 503 + `{code, message}`（Rust 客户端按顶层 message 解析）。
"""

from __future__ import annotations

import sys
import unittest
from dataclasses import replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from starlette.testclient import TestClient  # noqa: E402

import app.main as main  # noqa: E402


class PlanNotConfiguredTest(unittest.TestCase):
    def setUp(self) -> None:
        # 强制走"未配置密钥"分支：与开发者本机是否配了 key 无关，保证离线确定性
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

    def test_plan_returns_503_with_controlled_code(self) -> None:
        with TestClient(main.app) as client:
            response = client.post(
                "/internal/plan",
                json={"student": {"name": "测试学生"}, "targets": []},
            )
        self.assertEqual(response.status_code, 503)
        body = response.json()
        self.assertEqual(body.get("code"), "NOT_CONFIGURED")
        self.assertIn("message", body)


class ReportGenerateNotConfiguredTest(unittest.TestCase):
    """分析报告 llm 引擎：缺指标回 422、未配置密钥回受控 503（Rust 侧据此降级 rule）。"""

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

    def test_missing_metrics_returns_422(self) -> None:
        with TestClient(main.app) as client:
            response = client.post(
                "/internal/report/generate", json={"title": "测试报告"}
            )
        self.assertEqual(response.status_code, 422)

    def test_report_returns_503_with_controlled_code(self) -> None:
        with TestClient(main.app) as client:
            response = client.post(
                "/internal/report/generate",
                json={
                    "title": "测试报告",
                    "kind": "employment",
                    "scope": "platform",
                    "metrics": {"cohort": {"students": 3, "applications": 5}},
                },
            )
        self.assertEqual(response.status_code, 503)
        self.assertEqual(response.json().get("code"), "NOT_CONFIGURED")

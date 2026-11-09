"""离线自测：上游状态码 → 受控错误码的映射（不联网）。"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from app.llm import _map_status  # noqa: E402


class MapStatusTest(unittest.TestCase):
    def test_401_is_unauthorized(self) -> None:
        code, message = _map_status(401)
        self.assertEqual(code, "UNAUTHORIZED")
        self.assertIn("密钥", message)

    def test_402_is_balance_not_unauthorized(self) -> None:
        """402 是余额不足，密钥本身有效——不能提示用户换密钥。"""
        code, message = _map_status(402)
        self.assertEqual(code, "BALANCE_EXHAUSTED")
        self.assertIn("余额", message)
        self.assertNotIn("密钥", message)

    def test_400_is_invalid_request(self) -> None:
        self.assertEqual(_map_status(400)[0], "INVALID_REQUEST")

    def test_429_is_rate_limited(self) -> None:
        self.assertEqual(_map_status(429)[0], "RATE_LIMITED")

    def test_404_is_model_not_found(self) -> None:
        self.assertEqual(_map_status(404)[0], "MODEL_NOT_FOUND")

    def test_5xx_is_upstream(self) -> None:
        self.assertEqual(_map_status(503)[0], "UPSTREAM")


if __name__ == "__main__":
    unittest.main()

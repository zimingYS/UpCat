"""运行时密钥解析（管理端为准、环境变量兜底）的离线测试。"""

from __future__ import annotations

import asyncio
import unittest

from app import keys


class FakeResponse:
    def __init__(self, status: int, payload: dict | None) -> None:
        self.status_code = status
        self._payload = payload or {}

    def json(self) -> dict:
        return self._payload


class FakeClient:
    """记录调用次数；`payload` / `error` 控制返回，用于验证回退与缓存。"""

    def __init__(self, status: int = 200, payload: dict | None = None, error: Exception | None = None):
        self.status = status
        self.payload = payload
        self.error = error
        self.calls: list[dict] = []

    async def get(self, url, params=None, headers=None, timeout=None):  # noqa: ANN001
        self.calls.append({"url": url, "params": params, "headers": headers})
        if self.error:
            raise self.error
        return FakeResponse(self.status, self.payload)


class KeysResolveTest(unittest.TestCase):
    def setUp(self) -> None:
        keys.configure(url="", token="")
        keys._CACHE.clear()

    def test_admin_value_wins_over_env(self):
        keys.configure(url="http://backend/internal", token="t")
        client = FakeClient(
            payload={"data": {"kind": "llm", "key": "sk-from-admin", "configured": True}}
        )
        key = asyncio.run(keys.resolve(client, "llm", "sk-from-env"))
        self.assertEqual(key, "sk-from-admin")
        self.assertEqual(client.calls[0]["params"], {"kind": "llm"})
        self.assertEqual(client.calls[0]["headers"], {"X-Internal-Token": "t"})

    def test_falls_back_to_env_when_admin_empty(self):
        keys.configure(url="http://backend/internal", token="t")
        client = FakeClient(payload={"data": {"key": None, "configured": False}})
        self.assertEqual(asyncio.run(keys.resolve(client, "llm", "sk-from-env")), "sk-from-env")

    def test_falls_back_when_internal_endpoint_down(self):
        keys.configure(url="http://backend/internal", token="t")
        client = FakeClient(error=RuntimeError("connect error"))
        self.assertEqual(asyncio.run(keys.resolve(client, "search", "kb-from-env")), "kb-from-env")

    def test_non_200_is_treated_as_unavailable(self):
        keys.configure(url="http://backend/internal", token="t")
        client = FakeClient(status=503, payload={})
        self.assertEqual(asyncio.run(keys.resolve(client, "llm", "sk-env")), "sk-env")

    def test_result_is_cached_per_kind(self):
        keys.configure(url="http://backend/internal", token="t")
        client = FakeClient(payload={"data": {"key": "sk-admin"}})
        asyncio.run(keys.resolve(client, "llm", ""))
        asyncio.run(keys.resolve(client, "llm", ""))
        # 第二次命中缓存，不再回查管理端
        self.assertEqual(len(client.calls), 1)
        # 不同 kind 各有一份缓存
        asyncio.run(keys.resolve(client, "search", ""))
        self.assertEqual(len(client.calls), 2)

    def test_no_url_means_env_only(self):
        client = FakeClient(payload={"data": {"key": "sk-admin"}})
        self.assertEqual(asyncio.run(keys.resolve(client, "llm", "sk-env")), "sk-env")
        self.assertEqual(client.calls, [])

    def test_invalidate_forces_refetch_immediately(self):
        """管理端改完 key 会调 /internal/keys/invalidate：下一次取用必须重新回查。"""
        keys.configure(url="http://backend/internal", token="t")
        first = FakeClient(payload={"data": {"key": "sk-old"}})
        asyncio.run(keys.resolve(first, "llm", ""))
        self.assertEqual(len(first.calls), 1)

        # 未失效时命中缓存
        cached_client = FakeClient(payload={"data": {"key": "sk-new"}})
        self.assertEqual(asyncio.run(keys.resolve(cached_client, "llm", "")), "sk-old")
        self.assertEqual(cached_client.calls, [])

        # 失效后立刻拿到新值，不用等 60 秒 TTL
        self.assertEqual(keys.invalidate(), 1)
        self.assertEqual(asyncio.run(keys.resolve(cached_client, "llm", "")), "sk-new")
        self.assertEqual(len(cached_client.calls), 1)

    def test_empty_everywhere_returns_empty(self):
        keys.configure(url="http://backend/internal", token="t")
        self.assertEqual(asyncio.run(keys.resolve(FakeClient(payload={"data": {}}), "llm", "")), "")


if __name__ == "__main__":
    unittest.main()

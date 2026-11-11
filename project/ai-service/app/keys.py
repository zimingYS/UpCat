"""运行时密钥解析：**管理端为准，环境变量兜底**。

为什么单独一层：`api_keys` 表是管理端唯一能改密钥的入口，但业务代码启动时读的是
环境变量。两边不打通就会出现「后台换了 key，列表和余额都在变，实际调用还在用旧值」
这种最难排查的状态。

规则（与 Rust 侧 `infrastructure/runtime_key.rs` 完全一致，两边同语义）：

1. 先问 Rust 内网接口 `GET /internal/tools/api-key?kind=llm|search`；
2. 查不到（未配置 / 内网不通）→ 用调用方传入的环境变量值；
3. 结果按 kind 缓存 `TTL` 秒：后台改动近实时生效，也不会每次调用都回查一次。

`kind` 目前有三个：`llm`（对话模型）、`embedding`（向量化，Rust 侧用，Python 不取）、
`search`（联网搜索）。
"""

from __future__ import annotations

import time
from typing import Mapping

TTL_SECONDS = 60.0
_TIMEOUT = 3.0

_URL = ""
_TOKEN = ""
# kind → (取用时间, 密钥)；密钥为空串表示「哪儿都没配」
_CACHE: dict[str, tuple[float, str]] = {}


def configure(*, url: str = "", token: str = "") -> None:
    """注入内网接口地址与令牌；由 `main.lifespan` 启动时调用一次。"""
    global _URL, _TOKEN
    _URL = (url or "").strip()
    _TOKEN = (token or "").strip()


def cached(kind: str) -> str | None:
    """读缓存（不发起请求）：`None` 表示还没解析过，空串表示解析过但没配。"""
    hit = _CACHE.get(kind)
    if not hit or time.time() - hit[0] >= TTL_SECONDS:
        return None
    return hit[1]


def invalidate() -> int:
    """清空全部 kind 的缓存，返回清掉的条数。

    管理端改完密钥后由 Rust 调 `POST /internal/keys/invalidate` 触发：
    下一次取用立刻回查管理端，做到「保存即生效」，不用等 TTL。
    """
    count = len(_CACHE)
    _CACHE.clear()
    return count


def _store(kind: str, key: str) -> str:
    _CACHE[kind] = (time.time(), key)
    return key


async def resolve(client, kind: str, fallback: str = "") -> str:
    """取当前生效的密钥；空串表示未配置。

    网络异常不向上抛：搜索/对话本身的错误由各自链路处理，这里只负责"取不到就退"。
    """
    hit = cached(kind)
    if hit is not None:
        return hit

    key = ""
    if _URL and _TOKEN:
        try:
            response = await client.get(
                _URL,
                params={"kind": kind},
                headers={"X-Internal-Token": _TOKEN},
                timeout=_TIMEOUT,
            )
            if response.status_code == 200:
                payload = response.json() or {}
                # Rust 内网接口统一包一层 data；直接返回裸对象时也能读
                data = payload.get("data") if isinstance(payload, dict) else None
                if not isinstance(data, dict):
                    data = payload if isinstance(payload, dict) else {}
                key = str(data.get("key") or "").strip()
        except Exception:  # noqa: BLE001 - 内网接口不可用不等于业务失败
            key = ""

    if not key:
        key = (fallback or "").strip()
    return _store(kind, key)


async def warm(client, fallbacks: Mapping[str, str]) -> None:
    """启动时预热：把各 kind 解析一遍，让 `/health` 的能力位马上反映真实状态。

    逐条 best-effort：某一条取不到只影响那一条，不影响服务启动。
    """
    for kind, fallback in fallbacks.items():
        await resolve(client, kind, fallback)

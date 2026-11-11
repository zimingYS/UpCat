"""提示词库：管理端可编辑的 system prompt 片段（**管理端为准，代码默认兜底**）。

为什么单独一层：调措辞是运营动作（某类问题回答跑偏、需要临时加一条禁令），
走「改 `prompts.py` → 重建镜像 → 重启」这条链路反馈太慢。
这里从 Rust 内网接口拉管理端的启用项，按 `slug` 覆盖默认值：

- `base`              替换 `BASE_RULES`
- `intent_<意图>`     替换对应领域的侧重说明
- `extra_*`           追加在基础规则之后（可多条，按 `sort_order` 叠加）

取不到（未配置 / 内网不通 / 库里没有）时返回空库，调用方自然回落到代码默认值——
提示词库故障绝不能把对话本身搞挂。

缓存 `TTL_SECONDS` 秒：后台改完近实时生效，也不会每轮问答都回查一次。
"""

from __future__ import annotations

import time
from dataclasses import dataclass, field

TTL_SECONDS = 60.0
_TIMEOUT = 3.0

_URL = ""
_TOKEN = ""

# (取用时间, 快照)；None 表示还没拉过
_CACHE: tuple[float, "Library"] | None = None


@dataclass(frozen=True)
class Library:
    """一次拉取得到的提示词快照。空字段表示「用代码默认值」。"""

    base: str = ""
    intents: dict[str, str] = field(default_factory=dict)
    extras: tuple[str, ...] = ()

    def is_empty(self) -> bool:
        return not self.base and not self.intents and not self.extras


EMPTY = Library()


def configure(*, url: str = "", token: str = "") -> None:
    """注入内网接口地址与令牌；由 `main.lifespan` 启动时调用一次。"""
    global _URL, _TOKEN
    _URL = (url or "").strip()
    _TOKEN = (token or "").strip()


def snapshot() -> Library:
    """读缓存快照（不发起请求）；过期或从未拉过返回空库（= 用代码默认）。"""
    hit = _CACHE
    if hit is None:
        return EMPTY
    if time.time() - hit[0] >= TTL_SECONDS:
        return EMPTY
    return hit[1]


def _build(rows: list[dict]) -> Library:
    base = ""
    intents: dict[str, str] = {}
    extras: list[str] = []
    for row in sorted(rows, key=lambda item: int(item.get("sort_order") or 0)):
        slug = str(row.get("slug") or "").strip().lower()
        content = str(row.get("content") or "").strip()
        if not slug or not content:
            continue
        if slug == "base":
            # 多条基础规则时取 sort_order 最小的一条（排序已保证）
            base = base or content
        elif slug.startswith("intent_"):
            intents.setdefault(slug[len("intent_") :], content)
        else:
            extras.append(content)
    return Library(base=base, intents=intents, extras=tuple(extras))


async def refresh(client) -> Library:
    """拉取一次提示词库；失败返回当前可用快照，绝不抛异常。"""
    global _CACHE

    current = snapshot()
    if current is not EMPTY:
        return current
    if _CACHE is not None and time.time() - _CACHE[0] < TTL_SECONDS:
        # 拉过但确实是空库：命中缓存，不重复请求
        return _CACHE[1]
    if not _URL or not _TOKEN:
        return EMPTY

    library = EMPTY
    try:
        response = await client.get(
            _URL,
            headers={"X-Internal-Token": _TOKEN},
            timeout=_TIMEOUT,
        )
        if response.status_code == 200:
            payload = response.json() or {}
            data = payload.get("data") if isinstance(payload, dict) else None
            rows = (data or {}).get("prompts") if isinstance(data, dict) else None
            if isinstance(rows, list):
                library = _build([row for row in rows if isinstance(row, dict)])
    except Exception:  # noqa: BLE001 - 提示词库不可用不等于业务失败
        return _CACHE[1] if _CACHE is not None else EMPTY

    _CACHE = (time.time(), library)
    return library


def reset_cache() -> None:
    """清缓存（测试用）。"""
    global _CACHE
    _CACHE = None

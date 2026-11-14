"""工具契约（`docs/AI泛化能力设计.md` §10.3 / §10.4）。

一份 `ToolSpec` 管到底：名字同时是节点名、接口路径、引用类别与权限作用域的来源。
所有工具都是 `/internal/tools/{name}` 下的同构 POST，形状统一：

    Header  X-Internal-Token: 服务令牌
            X-Context-Token:  用户上下文令牌（L2/L3 必带，uid 只从它解出）
    Body    { query?, limit? }
    Resp    { data: { hits: [...], meta: { count, ms, degraded } } }

四条硬约束：uid 永不来自 body；失败返回空 hits 而不是 5xx；`max_items` 是注入上限；
一个工具只产出一类引用（工具粒度 = 引用粒度 = 权限粒度）。
"""

from __future__ import annotations

import time
from dataclasses import dataclass
from typing import Any

import httpx

from .config import Settings

# 上下文注入顺序：越靠前越"确定且属于你"（§10.6）
SECTION_ORDER: tuple[str, ...] = (
    "profile",
    "school",
    "job",
    "plan",
    "knowledge",
    "policy",
    "web",
)

SECTION_TITLES: dict[str, str] = {
    "profile": "【个人档案】",
    "school": "【院校库数据】",
    "job": "【岗位匹配】",
    "plan": "【规划进度】",
    "knowledge": "",
    "policy": "【政策条款】",
    "web": "【网络检索结果】",
}


@dataclass(frozen=True)
class ToolSpec:
    name: str
    label: str
    layer: str  # L1 公共事实 / L2 个人上下文 / L3 角色聚合
    citation: str | None  # 产出的引用 category；None = 不产引用
    scope: str  # public / self / teacher_scope / admin
    priority: int = 50  # 预算裁剪时的保留优先级（数字越小越先保留）
    max_items: int = 3
    timeout_ms: int = 800


TOOLS: dict[str, ToolSpec] = {
    "rag": ToolSpec(name="rag", label="知识库检索", layer="L1", citation="knowledge", scope="public", priority=40, max_items=6, timeout_ms=4000),
    "schools": ToolSpec(name="schools", label="院校库检索", layer="L1", citation="school", scope="public", priority=20, max_items=3, timeout_ms=4000),
    "web_search": ToolSpec(name="web_search", label="联网搜索", layer="L1", citation="web", scope="public", priority=90, max_items=4, timeout_ms=6000),
    "profile_context": ToolSpec(name="profile_context", label="个人档案", layer="L2", citation="profile", scope="self", priority=10, max_items=1),
    "job_match": ToolSpec(name="job_match", label="岗位匹配", layer="L2", citation="job", scope="self", priority=30, max_items=3),
}

# 单轮总注入预算（字符）：超预算按 priority 逆序丢弃整块，不做截断拼接
CONTEXT_BUDGET_CHARS = 4000


class ToolCall:
    """一次工具调用的结果（节点据此写 node_stats 与引用卡）。"""

    def __init__(
        self,
        spec: ToolSpec,
        hits: list[dict[str, Any]],
        meta: dict[str, Any],
        elapsed_ms: int,
        error: str | None = None,
    ) -> None:
        self.spec = spec
        self.hits = hits
        self.meta = meta
        self.elapsed_ms = elapsed_ms
        self.error = error

    @property
    def degraded(self) -> bool:
        return bool(self.meta.get("degraded")) or self.error is not None

    @property
    def detail(self) -> dict[str, Any]:
        detail: dict[str, Any] = {
            "tool": self.spec.name,
            "layer": self.spec.layer,
            "scope": self.spec.scope,
            "hits": len(self.hits),
            "status": "error" if self.error else "ok",
            "truncated": False,
        }
        if self.degraded:
            detail["degraded"] = True
        return detail


def tools_base_url(settings: Settings) -> str:
    """从 `RAG_URL` 推导工具根路径（`.../internal/tools`），省一份重复配置。"""
    url = (settings.rag_url or "").strip()
    if not url:
        return ""
    return url.rsplit("/", 1)[0]


def endpoint_for(settings: Settings, spec: ToolSpec) -> str:
    base = tools_base_url(settings)
    return f"{base}/{spec.name}" if base else ""


async def call_tool(
    client: httpx.AsyncClient,
    settings: Settings,
    spec: ToolSpec,
    *,
    context_token: str | None = None,
    query: str | None = None,
    limit: int | None = None,
) -> ToolCall:
    """执行一次工具调用。任何异常都折叠为「空 hits + degraded」，对话不中断。"""
    begin = time.perf_counter()
    url = endpoint_for(settings, spec)
    if not url or not settings.internal_token:
        return ToolCall(spec, [], {"degraded": True}, 0, error="not_configured")

    headers = {"X-Internal-Token": settings.internal_token}
    if context_token:
        headers["X-Context-Token"] = context_token
    body: dict[str, Any] = {}
    if query:
        body["query"] = query[:500]
    if limit:
        body["limit"] = int(limit)

    try:
        response = await client.post(
            url,
            json=body,
            headers=headers,
            timeout=min(spec.timeout_ms / 1000 + 0.2, 6.0),
        )
        response.raise_for_status()
        payload = response.json()
        data = payload.get("data") or {}
        hits = [hit for hit in (data.get("hits") or []) if isinstance(hit, dict)]
        meta = data.get("meta") or {}
        elapsed = int((time.perf_counter() - begin) * 1000)
        return ToolCall(spec, hits, meta, elapsed)
    except Exception:  # noqa: BLE001 - 工具失败必须可降级
        elapsed = int((time.perf_counter() - begin) * 1000)
        return ToolCall(spec, [], {"degraded": True}, elapsed, error="failed")


def fit_budget(sections: dict[str, str], budget: int = CONTEXT_BUDGET_CHARS) -> tuple[dict[str, str], bool]:
    """按 `SECTION_ORDER` 拼装上下文并裁剪到预算内。

    优先级高的块先占额度；超预算的整块丢弃（半截数据比没有数据更危险），
    返回 (保留下来的块, 是否发生裁剪)。
    """
    kept: dict[str, str] = {}
    used = 0
    truncated = False
    for key in SECTION_ORDER:
        chunk = sections.get(key)
        if not chunk:
            continue
        if used + len(chunk) > budget:
            truncated = True
            continue
        kept[key] = chunk
        used += len(chunk)
    return kept, truncated


def join_sections(sections: dict[str, str]) -> str:
    """按固定优先级拼成注入文本（块内已含标题）。"""
    parts: list[str] = []
    for key in SECTION_ORDER:
        chunk = sections.get(key)
        if chunk:
            parts.append(chunk)
    return "\n".join(parts)

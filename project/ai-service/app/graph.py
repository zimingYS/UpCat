"""LangGraph 编排：意图路由 → 知识检索 → 提示词装配。

分工：**图只装配上下文，不做持久化**。事件流由 `main.py` 边生成边下发，
Rust 侧负责转发、落库与记账（见 docs/log/数据流.md §9）。

为什么答案不放在图里生成：LangGraph 节点无法边跑边 yield 到 SSE，
放在节点外直连 `/chat/completions` 流式读取，token 才能逐块上屏；
图仍然承担"路由 + 上下文"这两件需要扩展的部分（新增 agent 只加节点）。
"""

from __future__ import annotations

import asyncio
import time
from typing import Any, AsyncIterator, Awaitable, Callable, TypedDict

import httpx
from langgraph.graph import END, StateGraph

from .config import Settings
from .prompts import system_prompt

# 关键词路由：零额外 token 开销，可预测、可测试。
# 命中多个领域时按下列顺序取第一个，`general` 兜底。
INTENT_RULES: list[tuple[str, tuple[str, ...]]] = [
    ("campus", ("请假", "宿舍", "奖学金", "助学金", "报销", "校园卡", "图书馆", "证明", "规章",
                "制度", "处分", "档案", "户口", "医保", "报到", "退宿", "办证", "流程")),
    ("study", ("考研", "保研", "推免", "留学", "雅思", "托福", "绩点", "gpa", "选课",
               "挂科", "重修", "论文", "答辩", "毕业", "实习学分")),
    ("career", ("简历", "面试", "offer", "求职", "招聘", "岗位", "秋招", "春招", "实习",
                "薪资", "三方", "签约", "投递", "职业规划")),
]


def classify(text: str) -> str:
    """按关键词判定意图；空文本归 `general`。"""
    lowered = text.lower()
    for intent, keywords in INTENT_RULES:
        if any(word in lowered for word in keywords):
            return intent
    return "general"


def classify_with_reason(text: str) -> tuple[str, str]:
    """判定意图并给出人可读的依据，用于执行过程卡片的「意图识别」详情。"""
    lowered = text.lower()
    for intent, keywords in INTENT_RULES:
        matched = [word for word in keywords if word in lowered]
        if matched:
            shown = "、".join(matched[:3])
            return intent, f"命中领域关键词：{shown}"
    return "general", "未命中领域关键词，按通用咨询处理"


def _stat(
    node: str,
    label: str,
    elapsed_ms: int,
    status: str = "end",
    detail: dict[str, Any] | None = None,
) -> dict[str, Any]:
    stat: dict[str, Any] = {"node": node, "label": label, "status": status, "elapsed_ms": elapsed_ms}
    if detail:
        stat["detail"] = detail
    return stat


class ChatState(TypedDict, total=False):
    question: str
    history: list[dict[str, str]]
    intent: str
    context: str
    citations: list[dict[str, Any]]
    node_stats: list[dict[str, Any]]
    system_prompt: str


Retriever = Callable[[str, int], Awaitable[list[dict[str, Any]]]]
"""节点开始钩子：`(node, label) -> None`，用于把"执行中"实时推给前端。"""
NodeStartHook = Callable[[str, str], Awaitable[None]]


async def _rag_retriever(settings: Settings, client: httpx.AsyncClient) -> Retriever:
    """Rust 内网检索接口的调用器；失败返回空列表（降级，不中断对话）。"""

    async def retrieve(query: str, limit: int) -> list[dict[str, Any]]:
        response = await client.post(
            settings.rag_url,
            json={"query": query, "limit": limit},
            headers={"X-Internal-Token": settings.internal_token},
            timeout=settings.rag_timeout,
        )
        response.raise_for_status()
        payload = response.json()
        hits = ((payload.get("data") or {}).get("hits")) or []
        return [hit for hit in hits if isinstance(hit, dict)]

    return retrieve


def build_graph(
    settings: Settings,
    retriever: Retriever,
    on_node_start: NodeStartHook | None = None,
) -> Any:
    """编译三节点图。`retriever` 可注入，便于单测不依赖网络。

    `on_node_start` 在每个节点**开始执行前**触发，前端据此点亮"执行中"；
    结束事件仍由节点返回的 `node_stats` 携带（含耗时与 detail）。
    """

    def wrap(node: str, label: str, handler: Callable[[ChatState], Awaitable[ChatState]]):
        async def runner(state: ChatState) -> ChatState:
            if on_node_start is not None:
                await on_node_start(node, label)
            return await handler(state)

        return runner

    async def route_node(state: ChatState) -> ChatState:
        begin = time.perf_counter()
        intent, reason = classify_with_reason(state.get("question", ""))
        elapsed = int((time.perf_counter() - begin) * 1000)
        return {
            "intent": intent,
            "node_stats": [
                *state.get("node_stats", []),
                _stat("router", "意图识别", elapsed, detail={"route": intent, "reason": reason}),
            ],
        }

    async def retrieve_node(state: ChatState) -> ChatState:
        begin = time.perf_counter()
        label = "知识库检索"
        detail = {"mode": "hybrid", "hits": 0}
        try:
            hits = await retriever(state.get("question", ""), settings.rag_limit)
        except Exception:  # 检索失败不影响回答：没有片段就按通用建议作答
            elapsed = int((time.perf_counter() - begin) * 1000)
            return {
                "citations": [],
                "context": "",
                "node_stats": [
                    *state.get("node_stats", []),
                    _stat("retrieve_knowledge", label, elapsed, status="error", detail=detail),
                ],
            }
        detail["hits"] = len(hits)

        blocks: list[str] = []
        citations: list[dict[str, Any]] = []
        for index, hit in enumerate(hits, start=1):
            title = str(hit.get("document_title") or "未命名文档")
            snippet = str(hit.get("excerpt") or "").strip().replace("\n", " ")
            if not snippet:
                continue
            blocks.append(f"[{index}]《{title}》{snippet[:400]}")
            citations.append(
                {
                    "chunk_id": hit.get("chunk_id"),
                    "document_id": hit.get("document_id"),
                    "title": title,
                    "snippet": snippet[:200],
                    "score": hit.get("score"),
                    "heading_path": hit.get("heading_path"),
                    "category": hit.get("category"),
                }
            )

        elapsed = int((time.perf_counter() - begin) * 1000)
        return {
            "context": "\n".join(blocks),
            "citations": citations,
            "node_stats": [
                *state.get("node_stats", []),
                _stat("retrieve_knowledge", label, elapsed, detail=detail),
            ],
        }

    async def compose_node(state: ChatState) -> ChatState:
        begin = time.perf_counter()
        prompt = system_prompt(state.get("intent", "general"), state.get("context", ""))
        elapsed = int((time.perf_counter() - begin) * 1000)
        return {
            "system_prompt": prompt,
            "node_stats": [
                *state.get("node_stats", []),
                _stat("compose_prompt", "装配提示词", elapsed),
            ],
        }

    graph = StateGraph(ChatState)
    graph.add_node("router", wrap("router", "意图识别", route_node))
    graph.add_node("retrieve_knowledge", wrap("retrieve_knowledge", "知识库检索", retrieve_node))
    graph.add_node("compose_prompt", wrap("compose_prompt", "装配提示词", compose_node))
    graph.set_entry_point("router")
    graph.add_edge("router", "retrieve_knowledge")
    graph.add_edge("retrieve_knowledge", "compose_prompt")
    graph.add_edge("compose_prompt", END)
    return graph.compile()


async def run_graph(
    settings: Settings,
    client: httpx.AsyncClient | None,
    question: str,
    history: list[dict[str, str]],
    retriever: Retriever | None = None,
) -> ChatState:
    """执行图；没有 RAG 配置时退回"空检索"（不打断对话）。"""
    if retriever is None:
        if client is not None and settings.rag_configured:
            retriever = await _rag_retriever(settings, client)
        else:
            async def empty(_query: str, _limit: int) -> list[dict[str, Any]]:
                return []

            retriever = empty

    graph = build_graph(settings, retriever)
    initial: ChatState = {"question": question, "history": history, "node_stats": []}
    return await graph.ainvoke(initial)


async def stream_graph(
    settings: Settings,
    client: httpx.AsyncClient | None,
    question: str,
    history: list[dict[str, str]],
    retriever: Retriever | None = None,
) -> AsyncIterator[tuple[str, Any]]:
    """逐节点执行图，按发生顺序产出 `(kind, data)`：

    - `("node", stat)`       每个节点**开始**（status=start）与**完成**（end/error）各一次
    - `("citations", list)`  检索节点完成后，命中的片段（含相似度分数）
    - `("state", state)`     图执行完毕，最终状态（intent/context/citations/node_stats）

    图在后台任务里跑，事件经队列实时转发：节点一开跑就能点亮"执行中"，
    而不是等整张图跑完再一次性回放。
    """
    if retriever is None:
        if client is not None and settings.rag_configured:
            retriever = await _rag_retriever(settings, client)
        else:
            async def empty(_query: str, _limit: int) -> list[dict[str, Any]]:
                return []

            retriever = empty

    initial: ChatState = {"question": question, "history": history, "node_stats": []}
    state: dict[str, Any] = dict(initial)
    queue: asyncio.Queue[tuple[str, Any]] = asyncio.Queue()

    async def on_node_start(node: str, label: str) -> None:
        await queue.put(("node", {"node": node, "label": label, "status": "start"}))

    graph = build_graph(settings, retriever, on_node_start)

    async def run() -> None:
        # 节点返回的 node_stats 是**累积全量**（沿用 ainvoke 的语义），
        # 流式时只下发增量，避免同一节点被回放多次。
        emitted = 0
        try:
            async for chunk in graph.astream(initial, stream_mode="updates"):
                for update in chunk.values():
                    state.update(update)
                    stats = update.get("node_stats", [])
                    for stat in stats[emitted:]:
                        await queue.put(("node", stat))
                    emitted = len(stats)
                    if "citations" in update:
                        await queue.put(("citations", update["citations"]))
            await queue.put(("state", state))
        except Exception as exc:  # 交给消费方按事件流错误处理
            await queue.put(("error", exc))

    task = asyncio.create_task(run())
    try:
        while True:
            kind, data = await queue.get()
            if kind == "state":
                yield "state", data
                return
            if kind == "error":
                raise data
            yield kind, data
    finally:
        if not task.done():
            task.cancel()


def build_messages(state: ChatState) -> list[dict[str, str]]:
    """system + 历史 + 本轮问题；历史由 Rust 传入（最多 8 条）。"""
    messages: list[dict[str, str]] = [
        {"role": "system", "content": state.get("system_prompt", "")}
    ]
    for item in state.get("history", []):
        role = item.get("role")
        content = (item.get("content") or "").strip()
        if role in ("user", "assistant") and content:
            messages.append({"role": role, "content": content[:2000]})
    messages.append({"role": "user", "content": state.get("question", "")})
    return messages

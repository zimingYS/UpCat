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
from .promptlib import refresh as refresh_prompts
from .promptlib import snapshot as prompt_snapshot
from .prompts import system_prompt
from .websearch import configure as configure_search
from .websearch import search_web

# 关键词路由：零额外 token 开销，可预测、可测试。
# 命中多个领域时按下列顺序取第一个，`general` 兜底。
# 顺序即优先级：campus（范围外）> chitchat（闲聊直答）> school（院校数据）> study > career。
INTENT_RULES: list[tuple[str, tuple[str, ...]]] = [
    ("campus", ("请假", "宿舍", "奖学金", "助学金", "报销", "校园卡", "图书馆", "在读证明",
                "规章制度", "处分", "档案", "户口", "医保", "报到证", "退宿", "办证")),
    ("chitchat", ("你好", "您好", "嗨", "hi", "hello", "在吗", "谢谢", "感谢", "再见", "拜拜",
                  "你是谁", "你叫什么", "你能做什么", "你会什么", "早上好", "中午好", "下午好",
                  "晚上好", "晚安")),
    # 院校库检索：问具体院校、分数线、位次、层次对比时触发（数据查 admission_records）
    ("school", ("院校", "分数线", "录取线", "录取分", "投档线", "位次", "985", "211", "双一流",
                "择校", "冲稳保", "冲一冲", "稳一稳", "保一保", "报录比", "招生简章", "大学", "学校")),
    ("study", ("考研", "保研", "推免", "留学", "雅思", "托福", "绩点", "gpa", "选课",
               "挂科", "重修", "论文", "答辩", "毕业", "实习学分")),
    ("career", ("简历", "面试", "offer", "求职", "招聘", "岗位", "秋招", "春招", "实习",
                "薪资", "三方", "签约", "投递", "职业规划")),
]

# 直答意图：跳过检索与联网，路由节点直接产出 system prompt，全链路只有 2 个节点。
# （campus 是范围外声明、chitchat 是身份/问候——都不需要任何资料来源。）
DIRECT_INTENTS = frozenset({"campus", "chitchat"})

# 意图 → Agent 显示名：执行过程卡的标题与 meta 帧都用它。
AGENT_LABELS: dict[str, str] = {
    "campus": "通用咨询 Agent",
    "chitchat": "通用咨询 Agent",
    "school": "院校库 Agent",
    "study": "升学规划 Agent",
    "career": "就业辅导 Agent",
    "general": "通用咨询 Agent",
}

# 入库枚举 → 展示名（院校库数据块与引用卡用）。
LEVEL_LABELS: dict[str, str] = {
    "985": "985",
    "211": "211",
    "double_first_class": "双一流",
    "undergraduate": "本科",
    "vocational": "专科",
    "overseas": "海外",
}
EXAM_LABELS: dict[str, str] = {
    "kaoyan": "考研",
    "baoyan": "保研",
    "liuxue": "留学",
}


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
    web_search: bool
    web_citations: list[dict[str, Any]]
    school_citations: list[dict[str, Any]]


Retriever = Callable[[str, int], Awaitable[list[dict[str, Any]]]]
"""节点开始钩子：`(node, label) -> None`，用于把"执行中"实时推给前端。"""
NodeStartHook = Callable[[str, str], Awaitable[None]]
WebSearcher = Callable[[str], Awaitable[list[dict[str, Any]]]]
SchoolSearcher = Callable[[str, int], Awaitable[list[dict[str, Any]]]]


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


async def _default_school_searcher(settings: Settings, client: httpx.AsyncClient) -> SchoolSearcher:
    """院校库检索调用器；未配置接口地址时返回 None（该意图退回普通升学链路）。"""

    async def search(query: str, limit: int) -> list[dict[str, Any]]:
        response = await client.post(
            settings.schools_url,
            json={"query": query, "limit": limit},
            headers={"X-Internal-Token": settings.internal_token},
            timeout=settings.rag_timeout,
        )
        response.raise_for_status()
        payload = response.json()
        hits = ((payload.get("data") or {}).get("hits")) or []
        return [hit for hit in hits if isinstance(hit, dict)]

    return search


def build_graph(
    settings: Settings,
    retriever: Retriever,
    searcher: WebSearcher | None = None,
    school_searcher: SchoolSearcher | None = None,
    on_node_start: NodeStartHook | None = None,
) -> Any:
    """编译流程图。`retriever`/`searcher`/`school_searcher` 可注入，便于单测不依赖网络。

    `on_node_start` 在每个节点**开始执行前**触发，前端据此点亮"执行中"；
    结束事件仍由节点返回的 `node_stats` 携带（含耗时与 detail）。

    子图路由（这就是节点数随问题类型浮动的原因）：
    - 直答意图（campus / chitchat）：router → END，链路只有「意图识别 + 生成回答」2 个节点，
      system prompt 由路由节点就地产出（compose 零 IO，直接内联）；
    - 普通意图（study / career / general）：router → 检索 →（联网）→ 装配 → END；
    - 院校意图（school）：在普通链路的检索之后多走一个「院校库检索」节点，
      查 admission_records 给模型喂真实分数线/位次。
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
        update: ChatState = {
            "intent": intent,
            "node_stats": [
                *state.get("node_stats", []),
                _stat("router", "意图识别", elapsed, detail={"route": intent, "reason": reason}),
            ],
        }
        if intent in DIRECT_INTENTS:
            # 直答路径没有检索节点来装配上下文：这里就地产出 system prompt，
            # 让链路收敛为「意图识别 → 生成回答」两个节点。
            update["system_prompt"] = system_prompt(intent, "", prompt_snapshot())
        return update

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

    async def web_search_node(state: ChatState) -> ChatState:
        """联网搜索：抓取网页结果并入上下文；失败静默降级（对话不中断）。"""
        begin = time.perf_counter()
        detail: dict[str, Any] = {"provider": "none", "hits": 0}
        try:
            results = await searcher(state.get("question", "")) if searcher else []
        except Exception:  # noqa: BLE001 - 搜索失败与检索失败同权：降级继续
            results = []
        detail["hits"] = len(results)
        if results:
            # 结果可能来自多个通路（API + 抓取补齐），按固定顺位汇总展示
            order = ("doubao", "so360", "sogou", "baidu", "bing")
            used = {str(item.get("engine") or "") for item in results}
            engines = [name for name in order if name in used]
            detail["provider"] = "+".join(engines) or "so360"

        if not results:
            elapsed = int((time.perf_counter() - begin) * 1000)
            return {
                "node_stats": [
                    *state.get("node_stats", []),
                    _stat("web_search", "联网搜索", elapsed, detail=detail),
                ],
            }

        blocks: list[str] = []
        web_citations: list[dict[str, Any]] = []
        for index, item in enumerate(results, start=1):
            title = str(item.get("title") or "").strip()
            url = str(item.get("url") or "").strip()
            snippet = str(item.get("snippet") or "").strip()
            if not title or not url:
                continue
            site = str(item.get("site") or "")
            blocks.append(f"[网{index}]《{title}》（{site}）：{snippet}")
            web_citations.append(
                {
                    "title": title,
                    "snippet": snippet,
                    "url": url,
                    "site": site,
                    "category": "web",
                }
            )

        elapsed = int((time.perf_counter() - begin) * 1000)
        return {
            # 网络片段排在知识库之后：模型优先用库内权威内容，网络做时效补充
            "context": "\n".join([*filter(None, [state.get("context", "")]),
                                  "【网络检索结果】", *blocks]),
            # 单独放 web_citations，避免与知识库 citations 的增量流重复下发
            "web_citations": web_citations,
            "node_stats": [
                *state.get("node_stats", []),
                _stat("web_search", "联网搜索", elapsed, detail=detail),
            ],
        }

    async def school_search_node(state: ChatState) -> ChatState:
        """院校库检索：只查 admission_records / institutions 的结构化数据。

        失败静默降级（与联网搜索同权）：没数据时模型按通用建议作答，不编造。
        """
        begin = time.perf_counter()
        label = "院校库检索"
        detail: dict[str, Any] = {"hits": 0}
        try:
            results = (
                await school_searcher(state.get("question", ""), settings.school_limit)
                if school_searcher
                else []
            )
        except Exception:  # noqa: BLE001 - 检索失败不打断对话
            results = []
        detail["hits"] = len(results)

        blocks: list[str] = []
        school_citations: list[dict[str, Any]] = []
        for index, hit in enumerate(results, start=1):
            name = str(hit.get("name") or "").strip()
            if not name:
                continue
            level_raw = str(hit.get("level") or "")
            level = LEVEL_LABELS.get(level_raw, level_raw)
            place = "、".join(
                filter(None, [str(hit.get("province") or ""), str(hit.get("city") or "")])
            )
            head = f"{name}（{level}{'·' if level and place else ''}{place}）"
            facts: list[str] = []
            if hit.get("min_rank") is not None:
                year = hit.get("min_rank_year") or "年份未知"
                facts.append(f"近年最低录取位次约 {hit['min_rank']}（{year}）")
            if hit.get("latest_min_score") is not None:
                exam_raw = str(hit.get("latest_exam_type") or "")
                exam = EXAM_LABELS.get(exam_raw, exam_raw)
                major = str(hit.get("latest_major") or "")
                facts.append(
                    f"{hit.get('latest_year') or ''}{exam}{major}最低分 {hit['latest_min_score']}"
                )
            summary = "；".join(facts) or "院校库暂无该院校的录取数据"
            blocks.append(f"[校{index}] {head}：{summary}")
            school_citations.append(
                {
                    "school_id": hit.get("institution_id"),
                    "title": name,
                    "snippet": summary,
                    "score": hit.get("score"),
                    "category": "school",
                    "level": level_raw,
                    "province": hit.get("province"),
                    "city": hit.get("city"),
                    "min_rank": hit.get("min_rank"),
                    "min_rank_year": hit.get("min_rank_year"),
                    "latest_major": hit.get("latest_major"),
                    "latest_exam_type": hit.get("latest_exam_type"),
                    "latest_year": hit.get("latest_year"),
                    "latest_min_score": hit.get("latest_min_score"),
                }
            )

        elapsed = int((time.perf_counter() - begin) * 1000)
        update: ChatState = {
            "node_stats": [
                *state.get("node_stats", []),
                _stat("school_search", label, elapsed, detail=detail),
            ],
        }
        if blocks:
            # 院校库数据插在知识库与网络之间：结构化事实优先级高于网页摘要
            update["context"] = "\n".join(
                [*filter(None, [state.get("context", "")]), "【院校库数据】", *blocks]
            )
            update["school_citations"] = school_citations
        return update

    async def compose_node(state: ChatState) -> ChatState:
        begin = time.perf_counter()
        # 提示词库由 `stream_graph` 在建图前预热（60s 缓存），这里只读快照：
        # 图节点内不做网络请求，避免把「装配提示词」这一步变成耗时黑洞
        prompt = system_prompt(
            state.get("intent", "general"),
            state.get("context", ""),
            prompt_snapshot(),
        )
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
    if searcher is not None:
        graph.add_node("web_search", wrap("web_search", "联网搜索", web_search_node))
    if school_searcher is not None:
        graph.add_node("school_search", wrap("school_search", "院校库检索", school_search_node))
    graph.add_node("compose_prompt", wrap("compose_prompt", "装配提示词", compose_node))
    graph.set_entry_point("router")

    # 直答意图：router → END（2 节点链路，system prompt 已在路由节点产出）
    graph.add_conditional_edges(
        "router",
        lambda state: END if state.get("intent") in DIRECT_INTENTS else "retrieve_knowledge",
        {"retrieve_knowledge": "retrieve_knowledge", END: END},
    )

    def _after_retrieve(state: ChatState) -> str:
        if state.get("intent") == "school" and school_searcher is not None:
            return "school_search"
        if searcher is not None and state.get("web_search"):
            return "web_search"
        return "compose_prompt"

    graph.add_conditional_edges(
        "retrieve_knowledge",
        _after_retrieve,
        {
            **({"school_search": "school_search"} if school_searcher is not None else {}),
            **({"web_search": "web_search"} if searcher is not None else {}),
            "compose_prompt": "compose_prompt",
        },
    )
    if school_searcher is not None:
        graph.add_conditional_edges(
            "school_search",
            lambda state: "web_search" if searcher is not None and state.get("web_search")
            else "compose_prompt",
            {
                **({"web_search": "web_search"} if searcher is not None else {}),
                "compose_prompt": "compose_prompt",
            },
        )
    if searcher is not None:
        # 条件边：开关关闭时跳过联网搜索，不产生轨迹节点
        graph.add_conditional_edges(
            "web_search",
            lambda _state: "compose_prompt",
            {"compose_prompt": "compose_prompt"},
        )
    graph.add_edge("compose_prompt", END)
    return graph.compile()


async def _default_searcher(settings: Settings, client: httpx.AsyncClient) -> WebSearcher:
    """默认搜索器：API 优先（豆包），抓取兜底；`WEB_SEARCH_ENABLED=false` 时返回 None。"""
    if not settings.web_search_enabled:
        return None

    # 供应商配置只注入一次：密钥由 websearch 内部按需解析（管理端优先，带 TTL 缓存）
    configure_search(
        provider=settings.web_search_provider,
        api_key=settings.doubao_search_api_key,
        api_url=settings.doubao_search_url,
    )

    async def search(query: str) -> list[dict[str, Any]]:
        return await search_web(client, query, settings.web_search_limit, settings.web_search_timeout)

    return search


async def run_graph(
    settings: Settings,
    client: httpx.AsyncClient | None,
    question: str,
    history: list[dict[str, str]],
    retriever: Retriever | None = None,
    searcher: WebSearcher | None = None,
    school_searcher: SchoolSearcher | None = None,
    use_web_search: bool = True,
) -> ChatState:
    """执行图；没有 RAG 配置时退回"空检索"（不打断对话）。"""
    if retriever is None:
        if client is not None and settings.rag_configured:
            retriever = await _rag_retriever(settings, client)
        else:
            async def empty(_query: str, _limit: int) -> list[dict[str, Any]]:
                return []

            retriever = empty
    if searcher is None and client is not None:
        searcher = await _default_searcher(settings, client)
    if school_searcher is None and client is not None and settings.schools_configured:
        school_searcher = await _default_school_searcher(settings, client)

    graph = build_graph(settings, retriever, searcher, school_searcher)
    initial: ChatState = {
        "question": question,
        "history": history,
        "node_stats": [],
        "web_search": bool(use_web_search and searcher is not None),
    }
    final = dict(await graph.ainvoke(initial))
    final["citations"] = [
        *final.get("citations", []),
        *final.get("school_citations", []),
        *final.get("web_citations", []),
    ]
    return final


async def stream_graph(
    settings: Settings,
    client: httpx.AsyncClient | None,
    question: str,
    history: list[dict[str, str]],
    retriever: Retriever | None = None,
    searcher: WebSearcher | None = None,
    school_searcher: SchoolSearcher | None = None,
    use_web_search: bool = True,
) -> AsyncIterator[tuple[str, Any]]:
    """逐节点执行图，按发生顺序产出 `(kind, data)`：

    - `("node", stat)`       每个节点**开始**（status=start）与**完成**（end/error）各一次
    - `("citations", list)`  检索/院校节点完成后，命中的片段（含相似度分数）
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
    if searcher is None and client is not None:
        searcher = await _default_searcher(settings, client)
    if school_searcher is None and client is not None and settings.schools_configured:
        school_searcher = await _default_school_searcher(settings, client)
    # 预热提示词库（失败不影响对话：回落代码默认值）
    if client is not None:
        await refresh_prompts(client)

    initial: ChatState = {
        "question": question,
        "history": history,
        "node_stats": [],
        "web_search": bool(use_web_search and searcher is not None),
    }
    state: dict[str, Any] = dict(initial)
    queue: asyncio.Queue[tuple[str, Any]] = asyncio.Queue()

    async def on_node_start(node: str, label: str) -> None:
        await queue.put(("node", {"node": node, "label": label, "status": "start"}))

    graph = build_graph(settings, retriever, searcher, school_searcher, on_node_start)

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
                    if "school_citations" in update:
                        await queue.put(("citations", update["school_citations"]))
                    if "web_citations" in update:
                        await queue.put(("citations", update["web_citations"]))
            # 收尾状态合并三类引用，done 帧一次性带全量
            state["citations"] = [
                *state.get("citations", []),
                *state.get("school_citations", []),
                *state.get("web_citations", []),
            ]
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

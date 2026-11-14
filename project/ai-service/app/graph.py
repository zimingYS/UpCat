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

from .agents import AGENT_LABELS, DIRECT_INTENTS, INTENT_RULES, agent_for, meta_actions, plan_for
from .config import Settings
from .promptlib import refresh as refresh_prompts
from .promptlib import snapshot as prompt_snapshot
from .prompts import system_prompt
from .tools import (
    SECTION_TITLES,
    TOOLS,
    ToolCall,
    ToolSpec,
    call_tool,
    fit_budget,
    join_sections,
)
from .websearch import configure as configure_search
from .websearch import search_web

# 意图、显示名、直答集合全部由 `agents.AGENTS` 注册表派生（§10.0）：
# 新增 Agent 只加一条 AgentSpec，不再分别维护三张表。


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
    # 身份：role 决定工具白名单，context_token 是 L2 工具的**唯一**身份来源
    role: str
    context_token: str
    # 上下文档位：按 section 收集，装配时按固定优先级拼接与裁剪（§10.6）
    sections: dict[str, str]
    context: str
    citations: list[dict[str, Any]]
    node_stats: list[dict[str, Any]]
    system_prompt: str
    web_search: bool
    web_citations: list[dict[str, Any]]
    school_citations: list[dict[str, Any]]
    personal_citations: list[dict[str, Any]]


Retriever = Callable[[str, int], Awaitable[list[dict[str, Any]]]]
"""节点开始钩子：`(node, label) -> None`，用于把"执行中"实时推给前端。"""
NodeStartHook = Callable[[str, str], Awaitable[None]]
WebSearcher = Callable[[str], Awaitable[list[dict[str, Any]]]]
SchoolSearcher = Callable[[str, int], Awaitable[list[dict[str, Any]]]]
"""L2 工具调用器：`(spec, query, context_token, limit) -> ToolCall`，便于单测注入假数据。"""
ToolCaller = Callable[[ToolSpec, str, "str | None", int], Awaitable[ToolCall]]


def _default_tool_caller(settings: Settings, client: httpx.AsyncClient) -> ToolCaller:
    async def call(
        spec: ToolSpec,
        query: str,
        context_token: str | None,
        limit: int,
    ) -> ToolCall:
        return await call_tool(
            client,
            settings,
            spec,
            context_token=context_token,
            query=query,
            limit=limit,
        )

    return call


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
    plan: tuple[str, ...] | None = None,
    tool_caller: ToolCaller | None = None,
) -> Any:
    """编译流程图。`retriever`/`searcher`/`school_searcher`/`tool_caller` 可注入，便于单测不依赖网络。

    `on_node_start` 在每个节点**开始执行前**触发，前端据此点亮"执行中"；
    结束事件仍由节点返回的 `node_stats` 携带（含耗时与 detail）。

    `plan` 是 Agent 的工具白名单（顺序即执行顺序，见 `agents.plan_for`）：
    **工具未配置 = 节点不存在**，节点数因此随意图浮动——
    - chitchat：router → END（2 节点链路的第 1 段，答案节点在图外）；
    - study/career/general：router → 检索 →（联网）→ 装配；
    - school：router → 检索 → 院校库 →（联网）→ 装配；
    - job：router → 个人档案 → 岗位匹配 →（联网）→ 装配；
    - profile：router → 个人档案 → 装配。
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
        block = "\n".join(blocks)
        return {
            "context": block,
            "sections": {**state.get("sections", {}), "knowledge": block},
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
        block = "\n".join([*filter(None, [state.get("context", "")]), "【网络检索结果】", *blocks])
        return {
            # 网络片段排在知识库之后：模型优先用库内权威内容，网络做时效补充
            "context": block,
            "sections": {**state.get("sections", {}), "web": "\n".join(["【网络检索结果】", *blocks])},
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
            update["sections"] = {
                **state.get("sections", {}),
                "school": "\n".join(["【院校库数据】", *blocks]),
            }
            update["school_citations"] = school_citations
        return update

    async def compose_node(state: ChatState) -> ChatState:
        begin = time.perf_counter()
        # 按固定优先级拼装并裁剪上下文（§10.6）：个人档案 > 院校 > 岗位 > 知识库 > 政策 > 网页
        kept, truncated = fit_budget(state.get("sections", {}))
        context = join_sections(kept)
        # 提示词库由 `stream_graph` 在建图前预热（60s 缓存），这里只读快照：
        # 图节点内不做网络请求，避免把「装配提示词」这一步变成耗时黑洞
        prompt = system_prompt(
            state.get("intent", "general"),
            context,
            prompt_snapshot(),
        )
        elapsed = int((time.perf_counter() - begin) * 1000)
        return {
            "system_prompt": prompt,
            "context": context,
            "node_stats": [
                *state.get("node_stats", []),
                _stat(
                    "compose_prompt",
                    "装配提示词",
                    elapsed,
                    detail={"chars": len(context), "truncated": truncated},
                ),
            ],
        }

    def personal_tool_node(name: str):
        """L2 个人上下文工具节点（profile_context / job_match）。

        身份只来自 `state["context_token"]`：Python 不掌握 uid，也无法伪造——
        令牌由 Rust 签发、内网工具验签，越权读取他人数据在这里被结构性堵死。
        """
        spec = TOOLS[name]

        async def node(state: ChatState) -> ChatState:
            begin = time.perf_counter()
            detail: dict[str, Any] = {"tool": spec.name, "hits": 0}
            call = None
            if tool_caller is not None:
                call = await tool_caller(
                    spec,
                    state.get("question", ""),
                    state.get("context_token"),
                    spec.max_items,
                )
            hits = call.hits if call else []
            detail.update({"hits": len(hits)})
            if call is not None:
                detail.update(call.detail)
                detail["ms"] = call.elapsed_ms
            elapsed = int((time.perf_counter() - begin) * 1000)

            update: ChatState = {
                "node_stats": [
                    *state.get("node_stats", []),
                    _stat(spec.name, spec.label, elapsed, detail=detail),
                ],
            }
            if not hits:
                return update

            if spec.name == "profile_context":
                profile = hits[0]
                facts: list[str] = []
                if profile.get("major"):
                    facts.append(f"专业：{profile['major']}")
                if profile.get("grade"):
                    facts.append(f"年级：{profile['grade']} 级")
                if profile.get("class_name"):
                    facts.append(f"班级：{profile['class_name']}")
                if profile.get("gpa") is not None:
                    facts.append(f"GPA：{profile['gpa']:.2f}")
                if profile.get("goal_direction"):
                    facts.append(f"目标方向：{profile['goal_direction']}")
                skills = profile.get("skills") or []
                if skills:
                    facts.append(f"技能标签：{'、'.join(str(s) for s in skills)}")
                block = "；".join(facts) or "档案信息尚未完善"
                update["sections"] = {
                    **state.get("sections", {}),
                    "profile": f"{SECTION_TITLES['profile']}姓名：{profile.get('title') or '本人'}；{block}",
                }
                update["personal_citations"] = [
                    {
                        "category": "profile",
                        "title": profile.get("title") or "我的档案",
                        "snippet": profile.get("snippet") or block,
                        "display_name": profile.get("display_name"),
                        "college": profile.get("college"),
                        "major": profile.get("major"),
                        "grade": profile.get("grade"),
                        "class_name": profile.get("class_name"),
                        "gpa": profile.get("gpa"),
                        "goal_direction": profile.get("goal_direction"),
                        "skills": skills,
                        "tool": spec.name,
                        "scope": "self",
                    }
                ]
                return update

            # job_match：一行一岗，带匹配分与命中/待补技能
            lines: list[str] = []
            for index, hit in enumerate(hits, start=1):
                lines.append(
                    f"[岗{index}] {hit.get('title')}｜匹配分 {hit.get('match_score')}"
                    f"｜命中：{'、'.join(hit.get('hit_skills') or []) or '—'}"
                    f"｜待补：{'、'.join(hit.get('missing_skills') or []) or '无'}"
                )
            update["sections"] = {
                **state.get("sections", {}),
                "job": "\n".join([SECTION_TITLES["job"], *lines]),
            }
            update["personal_citations"] = [
                {**hit, "tool": spec.name, "scope": "self"} for hit in hits
            ]
            return update

        return node

    # ---- 编译：Agent 的工具白名单直接决定节点与边（§10.0）----
    graph = StateGraph(ChatState)
    graph.add_node("router", wrap("router", "意图识别", route_node))
    graph.add_node("compose_prompt", wrap("compose_prompt", "装配提示词", compose_node))

    chain: list[str] = []
    for tool in plan or ():
        if tool == "rag":
            graph.add_node("retrieve_knowledge", wrap("retrieve_knowledge", "知识库检索", retrieve_node))
            chain.append("retrieve_knowledge")
        elif tool == "schools" and school_searcher is not None:
            graph.add_node("school_search", wrap("school_search", "院校库检索", school_search_node))
            chain.append("school_search")
        elif tool == "web_search" and searcher is not None:
            graph.add_node("web_search", wrap("web_search", "联网搜索", web_search_node))
            chain.append("web_search")
        elif tool in ("profile_context", "job_match"):
            graph.add_node(tool, wrap(tool, TOOLS[tool].label, personal_tool_node(tool)))
            chain.append(tool)

    graph.set_entry_point("router")

    # 直答意图（问候/身份）：router → END（2 节点链路，system prompt 已在路由节点产出）
    first = chain[0] if chain else "compose_prompt"
    graph.add_conditional_edges(
        "router",
        lambda state: END if state.get("intent") in DIRECT_INTENTS else first,
        {first: first, END: END},
    )
    for index, name in enumerate(chain):
        nxt = chain[index + 1] if index + 1 < len(chain) else "compose_prompt"
        graph.add_edge(name, nxt)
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


def effective_plan(
    intent: str,
    role: str,
    *,
    searcher: WebSearcher | None,
    school_searcher: SchoolSearcher | None,
    use_web_search: bool,
) -> tuple[str, ...]:
    """把 Agent 的工具白名单落成实际可执行的节点顺序。

    工具未配置或服务未启用 → 该节点不进入图（而不是空跑）；联网永远排在最后。
    """
    if intent in DIRECT_INTENTS:
        return ()
    plan = [tool for tool in plan_for(intent, role)]
    if "schools" in plan and school_searcher is None:
        plan.remove("schools")
    if use_web_search and searcher is not None:
        plan.append("web_search")
    return tuple(plan)


async def run_graph(
    settings: Settings,
    client: httpx.AsyncClient | None,
    question: str,
    history: list[dict[str, str]],
    retriever: Retriever | None = None,
    searcher: WebSearcher | None = None,
    school_searcher: SchoolSearcher | None = None,
    use_web_search: bool = True,
    context_token: str | None = None,
    role: str = "student",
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

    intent, _reason = classify_with_reason(question)
    plan = effective_plan(
        intent,
        role,
        searcher=searcher,
        school_searcher=school_searcher,
        use_web_search=use_web_search,
    )
    tool_caller = _default_tool_caller(settings, client) if client is not None else None
    graph = build_graph(
        settings,
        retriever,
        searcher,
        school_searcher,
        plan=plan,
        tool_caller=tool_caller,
    )
    initial: ChatState = {
        "question": question,
        "history": history,
        "node_stats": [],
        "sections": {},
        "role": role,
        "context_token": context_token or "",
        "web_search": bool(use_web_search and searcher is not None),
    }
    final = dict(await graph.ainvoke(initial))
    final["citations"] = [
        *final.get("citations", []),
        *final.get("school_citations", []),
        *final.get("personal_citations", []),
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
    context_token: str | None = None,
    role: str = "student",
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
        "sections": {},
        "role": role,
        "context_token": context_token or "",
        "web_search": bool(use_web_search and searcher is not None),
    }
    state: dict[str, Any] = dict(initial)
    queue: asyncio.Queue[tuple[str, Any]] = asyncio.Queue()

    async def on_node_start(node: str, label: str) -> None:
        await queue.put(("node", {"node": node, "label": label, "status": "start"}))

    intent, _reason = classify_with_reason(question)
    plan = effective_plan(
        intent,
        role,
        searcher=searcher,
        school_searcher=school_searcher,
        use_web_search=use_web_search,
    )
    tool_caller = _default_tool_caller(settings, client) if client is not None else None
    graph = build_graph(
        settings,
        retriever,
        searcher,
        school_searcher,
        on_node_start,
        plan=plan,
        tool_caller=tool_caller,
    )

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
                    if "personal_citations" in update:
                        await queue.put(("citations", update["personal_citations"]))
                    if "web_citations" in update:
                        await queue.put(("citations", update["web_citations"]))
            # 收尾状态合并引用（知识库 → 院校 → 个人 → 网页），done 帧一次性带全量
            state["citations"] = [
                *state.get("citations", []),
                *state.get("school_citations", []),
                *state.get("personal_citations", []),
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

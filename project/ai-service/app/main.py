"""校智通 AI 服务（FastAPI）：只产出事件流，不碰任何业务表。

对外只暴露两个接口，且都只在内网可达（compose 网络 `campuslife`）：
- `GET  /health`                服务存活与配置状态（Rust 运维探针用）
- `POST /internal/chat/stream`  SSE 事件流（Rust `/api/v1/ai/chat/stream` 逐帧转发）

事件命名沿用 docs/contract/02-事件契约.md：meta / node / citation / token / done / error。
"""

from __future__ import annotations

import json
import logging
import time
import uuid
from contextlib import asynccontextmanager
from typing import Any, AsyncIterator

import httpx
from fastapi import FastAPI, Header, HTTPException, Request
from fastapi.responses import StreamingResponse
from pydantic import BaseModel, Field

from .config import Settings
from .graph import build_messages, stream_graph
from .llm import LlmError, stream_chat

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s level=%(levelname)s service=ai %(message)s",
)
logger = logging.getLogger("upcat.ai")

settings = Settings.from_env()


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncIterator[None]:
    app.state.http = httpx.AsyncClient()
    if not settings.llm_configured:
        logger.warning("llm_not_configured hint=set LLM_API_KEY to enable chat")
    if not settings.internal_token:
        logger.warning("internal_token_empty hint=internal endpoints accept any caller")
    yield
    await app.state.http.aclose()


app = FastAPI(title="UpCat AI Service", version="0.1.0", lifespan=lifespan)


class HistoryItem(BaseModel):
    role: str = Field(max_length=16)
    content: str = Field(default="", max_length=4000)


class ChatRequest(BaseModel):
    session_id: str = Field(min_length=1, max_length=64)
    user_id: str | None = None
    trace_id: str | None = None
    content: str = Field(min_length=1, max_length=2000)
    history: list[HistoryItem] = Field(default_factory=list)


def _authorize(token: str | None) -> None:
    """内网互信：配置了 INTERNAL_TOKEN 就强校验，未配置时放行（仅限开发）。"""
    if settings.internal_token and token != settings.internal_token:
        raise HTTPException(status_code=401, detail="invalid internal token")


def _sse(event: str, data: dict[str, Any]) -> str:
    return f"event: {event}\ndata: {json.dumps(data, ensure_ascii=False)}\n\n"


@app.get("/health")
async def health() -> dict[str, Any]:
    return {
        "status": "ok",
        "service": "upcat-ai",
        "version": app.version,
        "llm_configured": settings.llm_configured,
        "model": settings.llm_model if settings.llm_configured else None,
        "provider": settings.llm_provider if settings.llm_configured else None,
        "rag_configured": settings.rag_configured,
    }


@app.get("/internal/health")
async def internal_health() -> dict[str, Any]:
    """与 Rust 运维探针约定的别名。"""
    return await health()


@app.post("/internal/chat/stream")
async def chat_stream(
    request: Request,
    body: ChatRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> StreamingResponse:
    _authorize(x_internal_token)

    trace_id = body.trace_id or uuid.uuid4().hex
    started = time.perf_counter()
    client: httpx.AsyncClient = request.app.state.http
    question = body.content.strip()
    history = [item.model_dump() for item in body.history][-settings.history_limit :]

    async def events() -> AsyncIterator[str]:
        # 首帧注释行：让代理与浏览器立刻建立流，而不是等图跑完
        yield ": ping\n\n"
        seq = 1
        # meta 先行：前端拿到 trace_id 即可渲染"执行中"卡片，意图随 router 节点补发
        yield _sse(
            "meta",
            {
                "seq": seq,
                "trace_id": trace_id,
                "session_id": body.session_id,
                # 模型来源随首帧下发：前端据此立刻渲染"聊天尾巴"，不必等收尾
                "model": settings.model_badge,
            },
        )

        state: dict[str, Any] = {}
        try:
            async for kind, data in stream_graph(settings, client, question, history):
                if kind == "node":
                    seq += 1
                    yield _sse("node", {"seq": seq, "label": data.get("label"), **data})
                elif kind == "citations":
                    for citation in data:
                        seq += 1
                        yield _sse("citation", {"seq": seq, **citation})
                elif kind == "state":
                    state = data
        except Exception as exc:  # 图内异常不该把连接变成 500，仍走事件流收尾
            logger.exception("graph_failed trace=%s err=%s", trace_id, exc)
            yield _sse("error", {"code": "GRAPH_FAILED", "message": "AI 编排执行失败"})
            return

        intent = state.get("intent", "general")
        citations = state.get("citations", [])
        yield _sse(
            "meta",
            {
                "seq": seq + 1,
                "trace_id": trace_id,
                "session_id": body.session_id,
                "agent_type": intent,
                "intent": intent,
                "model": settings.model_badge,
            },
        )
        seq += 2

        usage: dict[str, int] = {}
        chunks: list[str] = []
        answer_started = time.perf_counter()
        yield _sse("node", {"seq": seq, "node": "answer", "label": "生成回答", "status": "start"})
        seq += 1

        try:
            async for delta in stream_chat(client, settings, build_messages(state), usage):
                chunks.append(delta)
                yield _sse("token", {"seq": seq, "text": delta})
                seq += 1
        except LlmError as exc:
            logger.warning("llm_failed trace=%s code=%s status=%s", trace_id, exc.code, exc.status)
            elapsed = int((time.perf_counter() - answer_started) * 1000)
            # 失败也把节点标成 error：监控页的时间线才不会停在"进行中"
            yield _sse(
                "node",
                {
                    "seq": seq,
                    "node": "answer",
                    "label": "生成回答",
                    "status": "error",
                    "elapsed_ms": elapsed,
                },
            )
            yield _sse("error", {"seq": seq + 1, "code": exc.code, "message": exc.message})
            return
        except Exception as exc:  # noqa: BLE001 - 兜底也要给前端一个可读收尾
            logger.exception("llm_unexpected trace=%s err=%s", trace_id, exc)
            yield _sse("error", {"seq": seq, "code": "INTERNAL", "message": "生成回答时发生异常"})
            return

        answer_ms = int((time.perf_counter() - answer_started) * 1000)
        yield _sse(
            "node",
            {
                "seq": seq,
                "node": "answer",
                "label": "生成回答",
                "status": "end",
                "elapsed_ms": answer_ms,
            },
        )
        seq += 1
        yield _sse(
            "done",
            {
                "seq": seq,
                "trace_id": trace_id,
                "finish_reason": "stop",
                "intent": intent,
                "usage": usage,
                "total_ms": int((time.perf_counter() - started) * 1000),
                "content": "".join(chunks),
                "citations": citations,
                "model": settings.model_badge,
            },
        )

    headers = {
        "Cache-Control": "no-cache, no-transform",
        "X-Accel-Buffering": "no",
    }
    return StreamingResponse(events(), media_type="text/event-stream", headers=headers)


class PlanRequest(BaseModel):
    """升学规划生成请求（Rust `POST /internal/plan`）。"""

    student: dict[str, Any] = Field(default_factory=dict)
    focus: dict[str, Any] | None = None
    targets: list[dict[str, Any]] = Field(default_factory=list)


PLAN_SYSTEM_PROMPT = (
    "你是升学与职业规划专家。根据学生画像与目标院校/岗位，产出一份可执行的备考规划。"
    "只输出一个 JSON 对象，不要多余文字或代码块围栏，结构为："
    '{"title": "规划标题", "content": {"phases": [{"title": "阶段名", "weeks": "建议周数", '
    '"focus": "阶段重点", "tasks": ["任务1", "任务2"]}], "advice": ["建议1", "建议2"]}}。'
    "阶段 3-5 个，按时间顺序覆盖从现在到考试/投递；任务要具体可执行；使用简体中文。"
)


def _plan_prompt(body: PlanRequest) -> list[dict[str, str]]:
    student = {k: v for k, v in body.student.items() if v}
    payload = {"student": student, "focus": body.focus, "targets": body.targets}
    return [
        {"role": "system", "content": PLAN_SYSTEM_PROMPT},
        {"role": "user", "content": json.dumps(payload, ensure_ascii=False)},
    ]


def _extract_json(text: str) -> dict[str, Any]:
    """宽松解析：剥掉代码围栏，取第一个完整的 JSON 对象。"""
    cleaned = text.strip()
    if cleaned.startswith("```"):
        cleaned = cleaned.strip("`")
        if cleaned.startswith("json"):
            cleaned = cleaned[4:]
    start = cleaned.find("{")
    end = cleaned.rfind("}")
    if start == -1 or end <= start:
        raise ValueError("模型输出不含 JSON 对象")
    return json.loads(cleaned[start : end + 1])


@app.post("/internal/plan")
async def generate_plan(
    request: Request,
    body: PlanRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> dict[str, Any]:
    _authorize(x_internal_token)
    client: httpx.AsyncClient = request.app.state.http
    messages = _plan_prompt(body)
    chunks: list[str] = []
    usage_sink: dict[str, int] = {}
    async for delta in stream_chat(client, settings, messages, usage_sink):
        chunks.append(delta)
    raw = "".join(chunks)
    logger.info("plan_raw_head=%s", raw[:300])
    try:
        parsed = _extract_json(raw)
    except ValueError:
        # 模型输出不合规时降级：把原文塞进 phases 第一项，保证调用方有可用结构
        logger.warning("plan_output_invalid len=%s", len(raw))
        parsed = {
            "title": "升学备考规划",
            "content": {
                "phases": [{"title": "规划原文", "weeks": None, "focus": None, "tasks": [raw[:2000]]}],
                "advice": [],
            },
        }
    content = parsed.get("content")
    if not isinstance(content, dict):
        # 模型可能省掉 content 包装，直接输出 {"phases": [...], "advice": [...]}
        if isinstance(parsed.get("phases"), list) or isinstance(parsed.get("advice"), list):
            content = parsed
        else:
            content = {}
    phases = content.get("phases") if isinstance(content.get("phases"), list) else []
    advice = content.get("advice") if isinstance(content.get("advice"), list) else []
    content = {"phases": phases, "advice": advice}
    return {
        "title": str(parsed.get("title") or "升学备考规划")[:120],
        "content": content,
        "usage": usage_sink,
        "model": settings.model_badge,
    }


if __name__ == "__main__":  # pragma: no cover - 本地调试入口
    import uvicorn

    uvicorn.run("app.main:app", host=settings.host, port=settings.port, reload=False)

"""升学猫 UpCat AI 服务（FastAPI）：只产出事件流，不碰任何业务表。

对外只暴露两个接口，且都只在内网可达（compose 网络 `upcat`）：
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
from fastapi.responses import JSONResponse, StreamingResponse
from pydantic import BaseModel, Field

from . import keys
from .config import Settings
from .agents import AGENT_LABELS, agent_for, meta_actions
from .graph import build_messages, stream_graph
from .llm import LlmError, stream_chat
from .ocr import ocr_images
from .promptlib import configure as configure_prompts
from .resume import (
    ExtractError,
    advise_prompt,
    decode_b64,
    extract_document,
    normalize_ai,
    normalize_sections,
    parse_prompt,
)

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s level=%(levelname)s service=ai %(message)s",
)
logger = logging.getLogger("upcat.ai")

settings = Settings.from_env()


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncIterator[None]:
    app.state.http = httpx.AsyncClient()
    # 运行时密钥解析：管理端为准、环境变量兜底（内网接口 + 令牌在这里注入）
    keys.configure(url=settings.api_key_url, token=settings.internal_token)
    # 预热一次，让 /health 的能力位与真实密钥状态一致（后台改 key 后 60 秒内刷新）
    await keys.warm(
        app.state.http,
        {"llm": settings.llm_api_key, "search": settings.doubao_search_api_key},
    )
    # 提示词库：管理端可编辑，取不到时回落代码默认值
    configure_prompts(url=settings.prompts_url, token=settings.internal_token)
    if not settings.llm_configured:
        logger.warning("llm_not_configured hint=set LLM_API_KEY to enable chat")
    if not settings.internal_token:
        logger.warning("internal_token_empty hint=internal endpoints accept any caller")
    yield
    await app.state.http.aclose()


app = FastAPI(title="UpCat AI Service", version="1.4.0", lifespan=lifespan)


class HistoryItem(BaseModel):
    role: str = Field(max_length=16)
    content: str = Field(default="", max_length=4000)


class ChatRequest(BaseModel):
    session_id: str = Field(min_length=1, max_length=64)
    # 用户上下文令牌：L2 个人数据工具的唯一身份来源（uid 从令牌解出，不在 body 里传）
    context_token: str | None = None
    roles: list[str] = Field(default_factory=list)
    trace_id: str | None = None
    content: str = Field(min_length=1, max_length=2000)
    history: list[HistoryItem] = Field(default_factory=list)
    # 智能联网搜索开关：前端输入区可切换；服务端 WEB_SEARCH_ENABLED=false 时整体关闭
    web_search: bool = True


def _authorize(token: str | None) -> None:
    """内网互信：配置了 INTERNAL_TOKEN 就强校验，未配置时放行（仅限开发）。"""
    if settings.internal_token and token != settings.internal_token:
        raise HTTPException(status_code=401, detail="invalid internal token")


def _sse(event: str, data: dict[str, Any]) -> str:
    return f"event: {event}\ndata: {json.dumps(data, ensure_ascii=False)}\n\n"


def _fail(status: int, code: str, message: str) -> JSONResponse:
    """受控失败：同时给出机器可读的 `code` 与人话 `message`。

    Rust 侧据此把 `error_code` 落到 `content.ai`，前端才能针对「扫描件 / 老 .doc」
    给不同的引导文案，而不是统一一句「解析失败」。
    """
    return JSONResponse(
        status_code=status,
        content={"code": code, "message": message, "detail": message},
    )


@app.get("/health")
async def health() -> dict[str, Any]:
    return {
        "status": "ok",
        "service": "upcat-ai",
        "version": app.version,
        "llm_configured": settings.llm_configured,
        "model": settings.llm_model if settings.llm_configured else None,
        "provider": settings.llm_provider if settings.llm_configured else None,
        # 扫描件 OCR 能力：false 时扫描版 PDF 会明确提示用户转格式
        "vision_configured": settings.vision_configured,
        "vision_model": settings.vlm_model if settings.vision_configured else None,
        "rag_configured": settings.rag_configured,
    }


@app.get("/internal/health")
async def internal_health() -> dict[str, Any]:
    """与 Rust 运维探针约定的别名。"""
    return await health()


@app.post("/internal/keys/invalidate")
async def invalidate_keys(
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> dict[str, Any]:
    """清空运行时密钥缓存（Rust 管理端改完 key 后调用）。

    只是丢缓存，不发起任何外呼；下一次对话 / 搜索会重新回查管理端，
    因此后台「保存即生效」，不必重启服务或等 60 秒 TTL。
    """
    _authorize(x_internal_token)
    cleared = keys.invalidate()
    logger.info("runtime key cache invalidated cleared=%s", cleared)
    return {"ok": True, "cleared": cleared}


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
        role = next((item for item in body.roles if item in ("student", "teacher", "admin")), "student")
        try:
            async for kind, data in stream_graph(
                settings,
                client,
                question,
                history,
                use_web_search=body.web_search,
                context_token=body.context_token,
                role=role,
            ):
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
                # Agent 显示名：前端执行过程卡标题直接用（升学规划 Agent / 院校库 Agent…）
                "agent": AGENT_LABELS.get(intent, AGENT_LABELS["general"]),
                # 入口按钮由注册表下发（label_key + path）：加 Agent 不用改前端
                "actions": meta_actions(intent, role),
                "tier": agent_for(intent, role).tier,
                "role": role,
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


class ResumeParseRequest(BaseModel):
    """简历文件解析请求（Rust `POST /internal/resume/parse`）。

    文件字节经 base64 传输：最大 10MB 原文件 → 约 13.7MB base64。
    """

    file_name: str = Field(min_length=1, max_length=200)
    content_b64: str = Field(min_length=8, max_length=16_000_000)


class ResumeAdviseRequest(BaseModel):
    """简历诊断请求（Rust `POST /internal/resume/advise`）。"""

    sections: list[dict[str, Any]] = Field(min_length=1)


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
    try:
        async for delta in stream_chat(client, settings, messages, usage_sink):
            chunks.append(delta)
    except LlmError as exc:
        # 密钥缺失/余额不足等模型侧故障：回受控 503，不让 FastAPI 变 500 堆栈
        logger.warning("plan_llm_failed code=%s message=%s", exc.code, exc.message)
        return _fail(503, exc.code, exc.message)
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


class SuggestionsRequest(BaseModel):
    """首页问题推荐请求（Rust `POST /internal/suggestions`）。

    Rust 侧组好用户上下文（学籍画像 + 近期提问），这里只负责让 LLM
    生成个性化、每次都不同的候选问题；temperature 调高保证多样性。
    """

    profile: dict[str, Any] = Field(default_factory=dict)
    recent_questions: list[str] = Field(default_factory=list)
    count: int = Field(default=8, ge=4, le=12)


SUGGESTIONS_SYSTEM_PROMPT = (
    "你是「升学猫 UpCat」的推荐助手，为升学院校与就业平台的学生生成打开 AI 对话页时看到的"
    "候选提问。要求：\n"
    "1. 每条是一个学生视角的完整问句，10~26 个字，简体中文，句尾不带问号也可；\n"
    "2. 覆盖不同主题：院校与分数线、考研/保研/留学、在招岗位与简历、政策时间节点、"
    "复习规划与测评，至少出现 4 类；\n"
    "3. 结合给出的用户画像（专业/年级/目标方向/技能）做个性化，例如软件工程专业可以问"
    "「软件工程考研哪些 211 性价比高」；\n"
    "4. 与近期已问过的问题避免重复，也不要是它们的简单改写；\n"
    "5. 只输出一个 JSON 对象，不要代码块围栏：{\"items\": [\"问题1\", \"问题2\", …]}。"
)


@app.post("/internal/suggestions")
async def generate_suggestions(
    request: Request,
    body: SuggestionsRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> dict[str, Any]:
    """个性化候选提问生成：失败时回 503，由 Rust 侧用模板池兜底。"""
    _authorize(x_internal_token)
    client: httpx.AsyncClient = request.app.state.http
    payload = {
        "profile": {k: v for k, v in body.profile.items() if v},
        "recent": body.recent_questions[:6],
        "count": body.count,
    }
    messages = [
        {"role": "system", "content": SUGGESTIONS_SYSTEM_PROMPT},
        {"role": "user", "content": json.dumps(payload, ensure_ascii=False)},
    ]
    usage_sink: dict[str, int] = {}
    try:
        chunks: list[str] = []
        async for delta in stream_chat(client, settings, messages, usage_sink, temperature=1.0):
            chunks.append(delta)
    except LlmError as exc:
        logger.warning("suggestions_llm_failed code=%s message=%s", exc.code, exc.message)
        return _fail(503, exc.code, exc.message)
    raw = "".join(chunks)
    try:
        parsed = _extract_json(raw)
        items = [str(item).strip() for item in parsed.get("items", []) if str(item).strip()]
    except (ValueError, AttributeError):
        logger.warning("suggestions_output_invalid len=%s head=%s", len(raw), raw[:120])
        items = []
    # 兜底裁剪与去重：模型偶发超量/重复，不把脏数据交给调用方
    seen: set[str] = set()
    deduped: list[str] = []
    for item in items:
        key = item[:40]
        if key not in seen:
            seen.add(key)
            deduped.append(item[:60])
        if len(deduped) >= body.count:
            break
    if len(deduped) < 4:
        return _fail(503, "INVALID_OUTPUT", "推荐结果不足，请稍后重试")
    return {"items": deduped, "model": settings.model_badge}


@app.post("/internal/resume/parse")
async def parse_resume(
    request: Request,
    body: ResumeParseRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
):
    """上传简历解析：抽取文本 →（扫描件则视觉 OCR）→ LLM 结构化 + 诊断建议。"""
    _authorize(x_internal_token)
    client: httpx.AsyncClient = request.app.state.http

    try:
        doc = extract_document(body.file_name, decode_b64(body.content_b64))
    except ExtractError as exc:
        logger.info("resume_extract_failed file=%s code=%s", body.file_name, exc.code)
        return _fail(422, exc.code, str(exc))
    except ValueError as exc:
        return _fail(422, "BAD_REQUEST", str(exc))

    text = doc.text
    ocr_used = False
    # 扫描件：文本层为空但页面有图 → 视觉模型识别，识别不出才提示用户换格式
    if doc.needs_ocr:
        ocr_text = await ocr_images(client, settings, doc.ocr_images)
        if ocr_text:
            text = (ocr_text + ("\n" + text if text.strip() else "")).strip()
            ocr_used = True
        elif len(text) < 20:
            if not settings.vision_configured:
                return _fail(
                    422,
                    "SCANNED_PDF_NO_OCR",
                    "这是扫描版 PDF（整页是图片），服务端未启用视觉识别。"
                    "请上传可复制文字的 PDF / .docx，或在编辑区粘贴简历内容",
                )
            return _fail(
                422,
                "SCANNED_PDF_OCR_FAILED",
                "扫描件文字识别失败（图片太模糊或模型服务不可用）。"
                "请上传可复制文字的 PDF / .docx，或在编辑区粘贴简历内容",
            )
        else:
            logger.info("resume_ocr_unavailable keep_partial_text chars=%s", len(text))

    usage: dict[str, int] = {}
    try:
        raw = await _collect_chat(client, parse_prompt(text), usage)
        parsed = _extract_json(raw)
    except (LlmError, ValueError) as exc:
        code = getattr(exc, "code", None)
        logger.warning("resume_parse_failed file=%s err=%s", body.file_name, exc)
        # 模型不可用（密钥/余额/网络/超时）上抛 503，由 Rust 侧降级为占位简历
        if code in ("NOT_CONFIGURED", "UNAUTHORIZED", "BALANCE_EXHAUSTED", "UPSTREAM", "TIMEOUT", "RATE_LIMITED"):
            raise HTTPException(status_code=503, detail=str(exc)) from exc
        # 模型输出不合规：降级为原文片段，保证上传链路不断
        parsed = {
            "sections": [{"title": "简历原文", "items": [text[:2000]]}],
            "ai": {"score": None, "summary": "AI 输出格式异常，已保存原文，可稍后重新解析", "suggestions": []},
        }

    sections = normalize_sections(parsed.get("sections"))
    ai = normalize_ai(parsed.get("ai"))
    ai["parsed_at"] = _now_iso()
    return {
        "sections": sections,
        "ai": ai,
        "usage": usage,
        "model": settings.model_badge,
        # 前端据此提示「已用视觉识别扫描件」，也便于排查
        "ocr": ocr_used,
        "pages": doc.pages,
    }


@app.post("/internal/resume/advise")
async def advise_resume(
    request: Request,
    body: ResumeAdviseRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> dict[str, Any]:
    """已有简历的诊断与优化：返回 score / summary / suggestions / optimized_sections。"""
    _authorize(x_internal_token)
    sections = normalize_sections(body.sections)
    if not sections:
        raise HTTPException(status_code=422, detail="简历内容为空，无法诊断")

    client: httpx.AsyncClient = request.app.state.http
    usage: dict[str, int] = {}
    try:
        raw = await _collect_chat(client, advise_prompt(sections), usage, max_tokens=4096)
        parsed = _extract_json(raw)
    except (LlmError, ValueError) as exc:
        code = getattr(exc, "code", None)
        logger.warning("resume_advise_failed err=%s", exc)
        if code in ("NOT_CONFIGURED", "UNAUTHORIZED", "BALANCE_EXHAUSTED", "UPSTREAM", "TIMEOUT", "RATE_LIMITED"):
            raise HTTPException(status_code=503, detail=str(exc)) from exc
        raise HTTPException(status_code=502, detail="AI 输出格式异常，请重试") from exc

    optimized = normalize_sections(parsed.get("optimized_sections"))
    if not optimized:
        # 模型没给优化稿时原样返回，保证「应用优化」按钮不会拿到空内容
        optimized = sections
    ai = normalize_ai(parsed)
    return {
        **ai,
        "optimized_sections": optimized,
        "usage": usage,
        "model": settings.model_badge,
    }


class AssessmentReportRequest(BaseModel):
    """霍兰德测评深度解读请求（Rust `POST /internal/assessment/report`）。

    分数由 Rust 侧按作答重算后传入，这里不再信任前端；画像背景用于个性化建议。
    """

    scores: dict[str, float] = Field(default_factory=dict)
    code: str = Field(default="", max_length=8)
    major: str | None = Field(default=None, max_length=80)
    grade: str | None = Field(default=None, max_length=40)
    goal: str | None = Field(default=None, max_length=40)


_ASSESS_SYSTEM = """你是高校生涯规划师，熟悉霍兰德职业兴趣理论（RIASEC）与中国校招/考研市场。
给定学生的六维兴趣分数（0-100）、兴趣代码、专业、年级与意向，输出一份可执行的深度解读。

只输出一个 JSON 对象：
{
  "profile": "120-200 字画像：这种兴趣组合意味着什么样的工作方式、什么让他们有成就感，避免贴标签",
  "strengths": [{"name": "优势名（4-8 字）", "evidence": "结合具体分数或兴趣代码的说明"}] 3 条,
  "fit_roles": [{"title": "具体岗位名", "match": 60-98 的整数, "reason": "为什么匹配，指向哪一维"}] 5 条,
  "fit_majors": [{"name": "专业或升学方向", "reason": "为什么适合"}] 3 条,
  "development": ["本学期就能开始做的具体动作"] 3 条,
  "interview_angles": ["可用于自我介绍/面试的故事角度"] 2 条,
  "risks": ["该兴趣组合可能带来的短板与应对方式"] 1-2 条
}

规则：
1. 所有结论必须能追溯到给出的分数维度，不要泛泛而谈；
2. fit_roles 必须具体到岗位（如「后端开发工程师」而不是「IT 行业」），按 match 降序；
3. 最高两维差值 ≤5 时按「均衡型」解读，不要硬套单一类型；
4. 结合给出的专业与年级给建议（大一重探索、大三重大四重落地）；
5. 中文作答，全文控制在 800 字以内，不要代码块围栏。"""


@app.post("/internal/assessment/report")
async def assessment_report(
    request: Request,
    body: AssessmentReportRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> dict[str, Any]:
    """霍兰德测评的 AI 深度解读（非流式）。"""
    _authorize(x_internal_token)
    if not body.scores:
        raise HTTPException(status_code=422, detail="缺少测评分数")

    client: httpx.AsyncClient = request.app.state.http
    usage: dict[str, int] = {}
    context = {
        "scores": body.scores,
        "code": body.code,
        "major": body.major,
        "grade": body.grade,
        "goal": body.goal,
    }
    messages = [
        {"role": "system", "content": _ASSESS_SYSTEM},
        {"role": "user", "content": "【测评与学籍信息】\n" + json.dumps(context, ensure_ascii=False)},
    ]
    try:
        raw = await _collect_chat(client, messages, usage, max_tokens=3072)
        parsed = _extract_json(raw)
    except (LlmError, ValueError) as exc:
        code = getattr(exc, "code", None)
        logger.warning("assessment_report_failed err=%s", exc)
        if code in ("NOT_CONFIGURED", "UNAUTHORIZED", "BALANCE_EXHAUSTED", "UPSTREAM", "TIMEOUT", "RATE_LIMITED"):
            raise HTTPException(status_code=503, detail=str(exc)) from exc
        raise HTTPException(status_code=502, detail="AI 输出格式异常，请重试") from exc

    return {**normalize_assessment_report(parsed), "usage": usage, "model": settings.model_badge}


def normalize_assessment_report(raw: Any) -> dict[str, Any]:
    """把模型输出裁成前端可稳定渲染的形状（限量 + 截断 + 分数夹紧）。"""
    if not isinstance(raw, dict):
        raw = {}

    def text(value: Any, limit: int) -> str:
        return str(value or "").strip()[:limit]

    roles: list[dict[str, Any]] = []
    for item in (raw.get("fit_roles") or [])[:5]:
        if not isinstance(item, dict) or not item.get("title"):
            continue
        try:
            match = int(item.get("match"))
        except (TypeError, ValueError):
            match = 75
        roles.append({
            "title": text(item.get("title"), 40),
            "match": max(0, min(100, match)),
            "reason": text(item.get("reason"), 200),
        })

    def dict_list(key: str, name_limit: int, extra_key: str) -> list[dict[str, str]]:
        out: list[dict[str, str]] = []
        for item in (raw.get(key) or [])[:3]:
            if isinstance(item, dict) and item.get("name"):
                out.append({
                    "name": text(item.get("name"), name_limit),
                    extra_key: text(item.get(extra_key), 200),
                })
        return out

    return {
        "profile": text(raw.get("profile"), 600),
        "strengths": dict_list("strengths", 40, "evidence"),
        "fit_roles": roles,
        "fit_majors": dict_list("fit_majors", 60, "reason"),
        "development": [text(x, 160) for x in (raw.get("development") or [])[:3] if text(x, 160)],
        "interview_angles": [text(x, 160) for x in (raw.get("interview_angles") or [])[:2] if text(x, 160)],
        "risks": [text(x, 160) for x in (raw.get("risks") or [])[:2] if text(x, 160)],
    }


async def _collect_chat(
    client: httpx.AsyncClient,
    messages: list[dict[str, str]],
    usage: dict[str, int],
    max_tokens: int | None = None,
) -> str:
    """流式收齐一轮回答（与 plan 端点同款模式）。

    `max_tokens` 透传给模型：结构化 JSON 输出（诊断/报告）需要更长上限。
    """
    chunks: list[str] = []
    async for delta in stream_chat(client, settings, messages, usage, max_tokens=max_tokens):
        chunks.append(delta)
    return "".join(chunks)


def _safe_score(value: Any) -> int | None:
    try:
        return max(0, min(100, int(value)))
    except (TypeError, ValueError):
        return None


def _now_iso() -> str:
    from datetime import datetime, timezone

    return datetime.now(timezone.utc).isoformat()


class ReportGenerateRequest(BaseModel):
    """分析报告 llm 引擎请求（由 Rust `ReportService` 调用）。

    `metrics` 是 Rust 侧从业务表实时聚合出的唯一数据来源；本服务不查库、
    不接收任何学生个人信息原文，只负责把数字组织成可读的分析语言。
    """

    title: str = Field(default="", max_length=80)
    kind: str = Field(default="employment", max_length=16)
    scope: str = Field(default="platform", max_length=16)
    scope_value: str | None = Field(default=None, max_length=80)
    metrics: dict[str, Any] = Field(default_factory=dict)


_REPORT_SYSTEM = """你是高校就业与升学数据中心的分析师，负责把聚合指标写成一份给教师/管理员看的中文分析报告。

输入是一份 JSON：报告标题、类型（employment/ability/market）、统计范围，
以及 metrics（大盘概览、简历状态分布、口径内学生群像）。

输出 Markdown 正文，必须包含四章，顺序固定：
## 样本与统计口径
## 当前进展
## 观察与解释
## 分组行动

规则：
1. **只能引用 metrics 里出现的数字**，不得推算、编造或补齐任何未给出的数字；
2. 不得输出学生姓名、学号、联系方式等个人信息，metrics 里也根本没有这些信息；
3. 用表格呈现指标、用短句解释含义，分母为 0 时明确写「暂无样本」而不是编造百分比；
4. 「分组行动」给 3-4 条两周内可执行的具体动作，指向数据里暴露的缺口；
5. 不要写 H1 大标题（页面已有报告标题），不要代码块围栏，全文 1200 字以内。"""


@app.post("/internal/report/generate")
async def generate_report_text(
    request: Request,
    body: ReportGenerateRequest,
    x_internal_token: str | None = Header(default=None, alias="X-Internal-Token"),
) -> dict[str, Any] | JSONResponse:
    """分析报告的 llm 引擎：用聚合指标生成 Markdown 正文。

    模型未配置或调用失败时返回 503，Rust 侧会降级为确定性模板并在正文注明，
    因此这里不需要（也不应该）自己编一份模板冒充模型输出。
    """
    _authorize(x_internal_token)
    if not body.metrics:
        return _fail(422, "INVALID_ARGUMENT", "缺少聚合指标")

    client: httpx.AsyncClient = request.app.state.http
    usage: dict[str, int] = {}
    context = {
        "title": body.title,
        "kind": body.kind,
        "scope": body.scope,
        "scope_value": body.scope_value,
        "metrics": body.metrics,
    }
    messages = [
        {"role": "system", "content": _REPORT_SYSTEM},
        {"role": "user", "content": "【报告口径与聚合指标】\n" + json.dumps(context, ensure_ascii=False)},
    ]
    try:
        raw = await _collect_chat(client, messages, usage, max_tokens=3072)
    except LlmError as exc:
        logger.warning("report_generate_failed err=%s", exc)
        if exc.code in ("NOT_CONFIGURED", "UNAUTHORIZED", "BALANCE_EXHAUSTED", "UPSTREAM", "TIMEOUT", "RATE_LIMITED"):
            return _fail(503, exc.code, str(exc))
        return _fail(502, "REPORT_FAILED", "AI 报告生成失败，请重试")

    content = raw.strip()
    # 模型偶尔会包一层 Markdown 代码围栏，落库前去掉
    if content.startswith("```"):
        content = content.split("\n", 1)[-1].rsplit("```", 1)[0].strip()
    if not content:
        return _fail(502, "REPORT_EMPTY", "模型返回空报告")

    summary = f"{body.title}：由大模型基于业务表聚合指标生成，数字口径与聚合模板引擎一致。"
    return {
        "summary": summary[:200],
        "content": content[:12000],
        "usage": usage,
        "model": settings.model_badge,
    }


if __name__ == "__main__":  # pragma: no cover - 本地调试入口
    import uvicorn

    uvicorn.run("app.main:app", host=settings.host, port=settings.port, reload=False)

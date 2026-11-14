"""OpenAI 兼容的流式 Chat 客户端（DeepSeek 默认）。

只做三件事：发请求、逐块吐出增量文本、把上游错误翻译成受控错误码。
**不透传**上游报文里的 key，也不把上游原始 error 直接甩给前端。
"""

from __future__ import annotations

import json
from typing import AsyncIterator

import httpx

from . import keys
from .config import Settings


class LlmError(Exception):
    """受控的模型错误；`code` 供上层映射成提示文案。"""

    def __init__(self, code: str, message: str, status: int | None = None) -> None:
        super().__init__(message)
        self.code = code
        self.message = message
        self.status = status


def _map_status(status: int) -> tuple[str, str]:
    if status in (401, 403):
        return "UNAUTHORIZED", "模型密钥无效或无权访问"
    if status == 402:
        # DeepSeek 等国内供应商用 402 表示账户余额不足（密钥本身是有效的）
        return "BALANCE_EXHAUSTED", "模型账户余额不足"
    if status == 400:
        return "INVALID_REQUEST", "模型请求参数不合法"
    if status == 429:
        return "RATE_LIMITED", "模型服务限流，请稍后再试"
    if status == 404:
        return "MODEL_NOT_FOUND", "模型名称不存在，请检查 LLM_MODEL"
    if 500 <= status < 600:
        return "UPSTREAM", "模型服务暂时不可用"
    return "INVALID_RESPONSE", f"模型服务返回异常状态 {status}"


async def stream_chat(
    client: httpx.AsyncClient,
    settings: Settings,
    messages: list[dict[str, str]],
    usage_sink: dict[str, int],
    temperature: float = 0.3,
    max_tokens: int | None = None,
) -> AsyncIterator[str]:
    """流式调用 `/chat/completions`，逐块 yield 文本增量。

    `usage_sink` 在流结束时被填入 `prompt_tokens / completion_tokens / total_tokens`
    （上游没给 usage 时按字符数估算，并在 `estimated` 标记）。

    `temperature` 默认 0.3（事实类任务求稳）；创意生成类（如问题推荐）调高以增加多样性。
    `max_tokens` 为单次覆盖：结构化 JSON 任务（简历诊断/测评报告）需要更长输出，
    不能被全局 1024 截断成非法 JSON。
    """
    if not settings.llm_configured:
        raise LlmError("NOT_CONFIGURED", "未配置模型密钥（LLM_API_KEY）")

    # 密钥以管理端为准（60 秒缓存），环境变量兜底：换 key 不用重启服务
    api_key = await keys.resolve(client, "llm", settings.llm_api_key)
    if not api_key:
        raise LlmError("NOT_CONFIGURED", "未配置模型密钥（LLM_API_KEY）")

    payload = {
        "model": settings.llm_model,
        "messages": messages,
        "stream": True,
        "max_tokens": max_tokens or settings.llm_max_tokens,
        "temperature": temperature,
        # DeepSeek 与 OpenAI 均支持：让最后一个 chunk 带上用量
        "stream_options": {"include_usage": True},
    }
    headers = {
        "Authorization": f"Bearer {api_key}",
        "Content-Type": "application/json",
        "Accept": "text/event-stream",
    }
    url = f"{settings.llm_base_url}/chat/completions"
    produced: list[str] = []

    try:
        async with client.stream(
            "POST", url, json=payload, headers=headers, timeout=settings.llm_timeout
        ) as response:
            if response.status_code != 200:
                code, message = _map_status(response.status_code)
                raise LlmError(code, message, response.status_code)

            async for line in response.aiter_lines():
                if not line or not line.startswith("data:"):
                    continue
                raw = line[5:].strip()
                if not raw or raw == "[DONE]":
                    continue
                try:
                    chunk = json.loads(raw)
                except json.JSONDecodeError:
                    continue

                if isinstance(chunk.get("usage"), dict):
                    for key in ("prompt_tokens", "completion_tokens", "total_tokens"):
                        value = chunk["usage"].get(key)
                        if isinstance(value, int):
                            usage_sink[key] = value

                for choice in chunk.get("choices") or []:
                    delta = (choice.get("delta") or {}).get("content")
                    if delta:
                        produced.append(delta)
                        yield delta
    except httpx.TimeoutException as exc:
        raise LlmError("TIMEOUT", "模型响应超时") from exc
    except httpx.HTTPError as exc:
        raise LlmError("UPSTREAM", "无法连接模型服务") from exc

    if not usage_sink.get("total_tokens"):
        # 上游未返回 usage：按中文字符约 1.6 字/token 粗估，并在字段上说明是估算值
        prompt_chars = sum(len(m.get("content", "")) for m in messages)
        completion_chars = sum(len(part) for part in produced)
        prompt_tokens = max(1, int(prompt_chars / 1.6))
        completion_tokens = max(1, int(completion_chars / 1.6))
        usage_sink.update(
            prompt_tokens=prompt_tokens,
            completion_tokens=completion_tokens,
            total_tokens=prompt_tokens + completion_tokens,
        )
        usage_sink["estimated"] = 1

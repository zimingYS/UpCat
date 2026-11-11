"""扫描件 OCR：把 PDF 页面图片交给视觉模型转成文字。

设计原则：
- **可选**：只有 `VLM_MODEL` + `VLM_API_KEY` 都配了才启用，否则返回 None 让上层降级提示。
- **不阻塞**：任何失败（超时 / 限流 / 余额 / 返回空）都返回 None，不抛给上传链路。
- **只认字**：提示词要求逐字转写、保留分段，不做总结或美化。
"""

from __future__ import annotations

import base64
import logging
from typing import Any

import httpx

from .config import Settings

logger = logging.getLogger("upcat.ai.ocr")

_OCR_SYSTEM = """你是 OCR 引擎。把图片中的简历文字逐字转写成纯文本。

规则：
1. 只输出图片里真实存在的文字，不总结、不补全、不翻译、不加解释。
2. 保留原有段落换行；表格按「单元格 | 单元格」的行格式输出。
3. 看不清的字用「□」占位，不要猜测。
4. 页眉页码、水印（如「仅供内部使用」）忽略。"""

_MAX_TOKENS = 2048
_TIMEOUT = 60.0


def _data_url(mime: str, blob: bytes) -> str:
    return f"data:{mime};base64,{base64.b64encode(blob).decode('ascii')}"


async def ocr_images(
    client: httpx.AsyncClient,
    settings: Settings,
    images: list[tuple[str, bytes]],
) -> str | None:
    """识别若干页面图片，返回拼接后的文本；不可用或失败时返回 None。"""
    if not images:
        return None
    if not settings.vision_configured:
        logger.info("ocr_skipped reason=vision_not_configured")
        return None

    content: list[dict[str, Any]] = [
        {"type": "text", "text": f"共 {len(images)} 张图片，按顺序转写全部文字。"}
    ]
    for mime, blob in images:
        content.append({"type": "image_url", "image_url": {"url": _data_url(mime, blob)}})

    payload = {
        "model": settings.vlm_model,
        "messages": [
            {"role": "system", "content": _OCR_SYSTEM},
            {"role": "user", "content": content},
        ],
        "max_tokens": _MAX_TOKENS,
        "temperature": 0.0,
    }
    headers = {
        "Authorization": f"Bearer {settings.vlm_api_key}",
        "Content-Type": "application/json",
    }

    try:
        response = await client.post(
            f"{settings.vlm_base_url}/chat/completions",
            json=payload,
            headers=headers,
            timeout=_TIMEOUT,
        )
    except httpx.HTTPError as exc:
        logger.warning("ocr_request_failed err=%s", exc)
        return None

    if response.status_code != 200:
        # 401/402/429 都只记一行日志：OCR 是增强能力，失败不能影响上传
        logger.warning("ocr_upstream_status status=%s body=%s", response.status_code, response.text[:200])
        return None

    try:
        body = response.json()
        text = "".join(
            (choice.get("message") or {}).get("content") or ""
            for choice in body.get("choices") or []
        )
    except (ValueError, AttributeError) as exc:
        logger.warning("ocr_bad_response err=%s", exc)
        return None

    text = text.strip()
    if len(text) < 20:
        logger.warning("ocr_empty_text len=%s", len(text))
        return None
    logger.info("ocr_ok images=%s chars=%s", len(images), len(text))
    return text

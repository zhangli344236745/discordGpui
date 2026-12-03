"""语音消息转录：调用 OpenAI 兼容的 /audio/transcriptions。"""

from __future__ import annotations

import httpx

from app.config import settings


class TranscriptionUnavailable(Exception):
    """未配置 STT 或配置不完整。"""


class TranscriptionFailed(Exception):
    """外部服务返回错误。"""


def is_configured() -> bool:
    return bool(settings.stt_base_url.strip() and settings.stt_api_key.strip())


async def transcribe_audio(data: bytes, filename: str, mime: str) -> str:
    if not is_configured():
        raise TranscriptionUnavailable
    url = settings.stt_base_url.rstrip("/") + "/audio/transcriptions"
    headers = {"Authorization": f"Bearer {settings.stt_api_key}"}
    files = {"file": (filename or "voice.ogg", data, mime or "application/octet-stream")}
    form = {"model": settings.stt_model}
    if settings.stt_language:
        form["language"] = settings.stt_language
    try:
        async with httpx.AsyncClient(timeout=settings.stt_timeout_seconds) as client:
            response = await client.post(url, headers=headers, files=files, data=form)
    except httpx.HTTPError as error:
        raise TranscriptionFailed(str(error)) from error
    if response.status_code >= 400:
        raise TranscriptionFailed(
            f"STT 服务返回 {response.status_code}: {response.text[:200]}"
        )
    try:
        text = (response.json().get("text") or "").strip()
    except ValueError:
        raise TranscriptionFailed("STT 响应不是 JSON") from None
    if not text:
        raise TranscriptionFailed("STT 未返回文本")
    return text

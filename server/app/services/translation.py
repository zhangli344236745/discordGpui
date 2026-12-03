"""消息翻译：调用 OpenAI 兼容的 chat completions。"""

from __future__ import annotations

import httpx

from app.config import settings


class TranslationUnavailable(Exception):
    pass


class TranslationFailed(Exception):
    pass


def is_configured() -> bool:
    return bool(settings.translate_base_url.strip() and settings.translate_api_key.strip())


async def translate_text(text: str, target: str) -> str:
    if not is_configured():
        raise TranslationUnavailable
    url = settings.translate_base_url.rstrip("/") + "/chat/completions"
    headers = {"Authorization": f"Bearer {settings.translate_api_key}"}
    body = {
        "model": settings.translate_model,
        "temperature": 0,
        "messages": [
            {
                "role": "system",
                "content": (
                    "You are a translation engine. Translate the user's message to "
                    f"{target}. Output only the translation, without quotes or notes."
                ),
            },
            {"role": "user", "content": text[:4000]},
        ],
    }
    try:
        async with httpx.AsyncClient(timeout=settings.translate_timeout_seconds) as client:
            response = await client.post(url, headers=headers, json=body)
    except httpx.HTTPError as error:
        raise TranslationFailed(str(error)) from error
    if response.status_code >= 400:
        raise TranslationFailed(
            f"翻译服务返回 {response.status_code}: {response.text[:200]}"
        )
    try:
        content = response.json()["choices"][0]["message"]["content"]
    except (ValueError, KeyError, IndexError, TypeError):
        raise TranslationFailed("翻译响应格式无效") from None
    text = str(content).strip()
    if not text:
        raise TranslationFailed("翻译服务未返回文本")
    return text

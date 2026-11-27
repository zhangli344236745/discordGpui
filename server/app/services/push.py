"""WebPush 投递：读取用户保存的端点，发送通知并按 404/410 清理失效端点。

VAPID 私钥未配置时保持「只保存端点、不投递」的演示行为。
"""

from __future__ import annotations

import asyncio
import json
import logging
from collections.abc import Callable
from typing import Any

from app.config import settings
from app.db import SessionLocal
from app.models import UserSettings

try:
    from pywebpush import WebPushException, webpush
except ImportError:  # pragma: no cover - 依赖缺失时禁用投递
    WebPushException = None  # type: ignore[assignment]
    webpush = None  # type: ignore[assignment]

log = logging.getLogger("server.push")

Sender = Callable[[str, dict, str], None]


class PushGone(Exception):
    """端点已失效（404/410）。"""

    status_code = 410


def enabled() -> bool:
    return bool(settings.push_vapid_private_key.strip()) and webpush is not None


def _default_sender(endpoint: str, keys: dict, data: str) -> None:
    if webpush is None:  # pragma: no cover - enabled() 已拦截
        raise RuntimeError("pywebpush 未安装")
    webpush(
        subscription_info={"endpoint": endpoint, "keys": keys},
        data=data,
        vapid_private_key=settings.push_vapid_private_key,
        vapid_claims={"sub": settings.push_vapid_subject},
    )


def _send_all(endpoints: list[dict], data: str, sender: Sender) -> tuple[list[dict], int]:
    kept: list[dict] = []
    removed = 0
    for item in endpoints:
        endpoint = item.get("endpoint") if isinstance(item, dict) else None
        if not endpoint:
            continue
        try:
            sender(endpoint, item.get("keys") or {}, data)
            kept.append(item)
        except Exception as error:  # noqa: BLE001
            status = getattr(error, "status_code", None)
            if status is None:
                response = getattr(error, "response", None)
                status = getattr(response, "status_code", None)
            if status in (404, 410):
                removed += 1
            else:
                log.warning("push failed endpoint=%s error=%s", endpoint, error)
                kept.append(item)
    return kept, removed


async def deliver(
    user_id: str,
    payload: dict[str, Any],
    sender: Sender | None = None,
) -> dict[str, int]:
    """向某用户的全部端点投递；返回 {sent, removed}。"""
    if sender is None and not enabled():
        return {"sent": 0, "removed": 0}
    async with SessionLocal() as db:
        row = await db.get(UserSettings, user_id)
        endpoints = list(row.push_endpoints or []) if row is not None else []
        if not endpoints:
            return {"sent": 0, "removed": 0}
        message = {
            "title": payload.get("title") or "新通知",
            "body": payload.get("body") or "",
            "kind": payload.get("kind") or "",
            "target_kind": payload.get("target_kind") or "",
            "target_id": payload.get("target_id") or "",
            "id": payload.get("id") or "",
        }
        data = json.dumps(message, ensure_ascii=False)
        kept, removed = await asyncio.to_thread(
            _send_all, endpoints, data, sender or _default_sender
        )
        if removed and row is not None:
            row.push_endpoints = kept
            await db.commit()
        sent = len(kept)
        if sent or removed:
            log.info("push user=%s sent=%d removed=%d", user_id, sent, removed)
        return {"sent": sent, "removed": removed}


__all__ = ["PushGone", "deliver", "enabled"]

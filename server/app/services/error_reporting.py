"""未处理错误聚合与可选 Webhook 告警。"""

from __future__ import annotations

import asyncio
import hashlib
import json
import logging
import time
import urllib.request

from sqlalchemy import delete, select

from app.config import settings
from app.db import SessionLocal, utcnow
from app.models import ErrorEvent

log = logging.getLogger("server.errors")
_last_alert: dict[str, float] = {}


def fingerprint(kind: str, path: str, message: str) -> str:
    raw = f"{kind}|{path}|{message}".encode()
    return hashlib.sha256(raw).hexdigest()[:32]


async def record(
    *,
    kind: str,
    message: str,
    path: str,
    method: str,
    status: int,
    request_id: str = "",
    trace_id: str = "",
) -> None:
    message = (message or "")[:1000]
    fp = fingerprint(kind, path, message)
    now = utcnow()
    try:
        async with SessionLocal() as db:
            row = await db.scalar(
                select(ErrorEvent).where(ErrorEvent.fingerprint == fp)
            )
            if row is None:
                db.add(
                    ErrorEvent(
                        fingerprint=fp,
                        kind=kind[:32],
                        message=message,
                        path=path[:255],
                        method=method[:16],
                        status=status,
                        request_id=request_id[:64],
                        trace_id=trace_id[:64],
                        count=1,
                        first_seen=now,
                        last_seen=now,
                    )
                )
            else:
                row.count += 1
                row.last_seen = now
                row.request_id = request_id[:64] or row.request_id
                row.trace_id = trace_id[:64] or row.trace_id
            await db.flush()
            if row is None:
                stale = (
                    await db.scalars(
                        select(ErrorEvent.id)
                        .order_by(ErrorEvent.last_seen.desc())
                        .offset(settings.error_event_limit)
                    )
                ).all()
                if stale:
                    await db.execute(
                        delete(ErrorEvent).where(ErrorEvent.id.in_(stale))
                    )
            await db.commit()
    except Exception:  # noqa: BLE001 - 上报失败不能影响原始错误
        log.exception("failed to record error event")
        return
    await _notify(fp, kind, path, message, status)


async def _notify(fp: str, kind: str, path: str, message: str, status: int) -> None:
    url = settings.alert_webhook_url.strip()
    if not url:
        return
    now = time.monotonic()
    last = _last_alert.get(fp)
    if last is not None and now - last < settings.alert_cooldown_seconds:
        return
    _last_alert[fp] = now
    payload = {
        "text": f"[dgpui][{kind}] {status} {path}\n{message[:500]}\nfingerprint={fp}"
    }

    def post() -> None:
        request = urllib.request.Request(
            url,
            data=json.dumps(payload).encode(),
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(request, timeout=3) as response:
            response.read()

    try:
        await asyncio.to_thread(post)
    except Exception:  # noqa: BLE001
        log.warning("alert webhook failed")

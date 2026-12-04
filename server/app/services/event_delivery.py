"""把 GatewayEvent 顺序投递到服务器事件订阅。"""

from __future__ import annotations

import asyncio
import hashlib
import hmac
import json
import logging

import httpx
from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.models import EventSubscription, GatewayEvent

log = logging.getLogger("server.event_delivery")
SCAN_SECONDS = 2
BATCH_SIZE = 20


async def _send(url: str, body: str, secret: str, event: str) -> tuple[int, str]:
    signature = hmac.new(secret.encode(), body.encode(), hashlib.sha256).hexdigest()
    headers = {
        "Content-Type": "application/json",
        "X-DGPUI-Event": event,
        "X-DGPUI-Signature": f"sha256={signature}",
    }
    async with httpx.AsyncClient(timeout=5) as client:
        response = await client.post(url, content=body, headers=headers)
    return response.status_code, "" if response.status_code < 400 else response.text[:300]


async def deliver_due() -> int:
    delivered = 0
    async with SessionLocal() as db:
        subs = (
            await db.scalars(select(EventSubscription).where(EventSubscription.active.is_(True)))
        ).all()
        for sub in subs:
            stmt = select(GatewayEvent).where(
                GatewayEvent.scope_kind == "server",
                GatewayEvent.scope_id == sub.server_id,
            )
            if sub.last_event_id:
                stmt = stmt.where(GatewayEvent.id > sub.last_event_id)
            events = (
                await db.scalars(stmt.order_by(GatewayEvent.id.asc()).limit(BATCH_SIZE))
            ).all()
            for event in events:
                if sub.events and event.event not in sub.events:
                    sub.last_event_id = event.id
                    continue
                body = json.dumps(
                    {
                        "id": event.id,
                        "event": event.event,
                        "server_id": event.scope_id,
                        "data": event.payload or {},
                        "created_at": event.created_at.isoformat(),
                    },
                    ensure_ascii=False,
                    default=str,
                )
                try:
                    status, error = await _send(sub.url, body, sub.secret, event.event)
                except Exception as exc:  # noqa: BLE001
                    status, error = 0, str(exc)[:300]
                sub.last_event_id = event.id
                sub.last_status = status
                sub.last_error = error
                sub.last_delivery_at = utcnow()
                delivered += 1
            await db.commit()
    return delivered


async def _run_forever() -> None:
    while True:
        try:
            await deliver_due()
        except Exception:  # noqa: BLE001
            log.exception("event delivery scan failed")
        await asyncio.sleep(SCAN_SECONDS)


def start() -> asyncio.Task:
    return asyncio.create_task(_run_forever())


async def stop(task: asyncio.Task | None) -> None:
    if task is not None:
        task.cancel()
        try:
            await task
        except asyncio.CancelledError:
            pass

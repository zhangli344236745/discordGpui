"""自定义状态过期扫描：到期后清除状态，并通知本人与好友刷新。"""

from __future__ import annotations

import asyncio
import logging
from datetime import datetime

from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.models import Friendship, User
from app.realtime import outbox
from app.realtime.events import Event

log = logging.getLogger("server.status")
SCAN_SECONDS = 30


async def run_once(now: datetime | None = None) -> int:
    now = now or utcnow()
    cleared = 0
    async with SessionLocal() as db:
        users = list(
            (
                await db.scalars(
                    select(User).where(
                        User.custom_status != "",
                        User.custom_status_expires_at.is_not(None),
                        User.custom_status_expires_at <= now,
                    )
                )
            ).all()
        )
        for user in users:
            user.custom_status = ""
            user.custom_status_expires_at = None
            cleared += 1
            outbox.queue(db, "user", user.id, Event.CUSTOM_STATUS_CLEARED, {})
            friend_ids = list(
                (
                    await db.scalars(
                        select(Friendship.friend_id).where(Friendship.user_id == user.id)
                    )
                ).all()
            )
            for friend_id in friend_ids:
                outbox.queue(
                    db,
                    "user",
                    friend_id,
                    Event.PRESENCE_UPDATE,
                    {
                        "user_id": user.id,
                        "status": "offline" if user.status == "invisible" else user.status,
                        "custom_status": "",
                    },
                )
        await db.commit()
    return cleared


async def _run_forever() -> None:
    while True:
        try:
            count = await run_once()
            if count:
                log.info("cleared %s expired custom status(es)", count)
        except Exception:  # noqa: BLE001
            log.exception("custom status expiry scan failed")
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

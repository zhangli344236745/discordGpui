"""值班交接扫描：轮班开始/结束时通知本人，并向下一班交接。"""

import asyncio
import logging

from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.models import Server, ServerOncallShift, User
from app.services import notifications, oncall

log = logging.getLogger("server.oncall")
SCAN_SECONDS = 30


async def run_once() -> int:
    sent = 0
    async with SessionLocal() as db:
        now = utcnow()
        starting = list(
            (
                await db.scalars(
                    select(ServerOncallShift).where(
                        ServerOncallShift.starts_at <= now,
                        ServerOncallShift.ends_at > now,
                        ServerOncallShift.start_notified_at.is_(None),
                    )
                )
            ).all()
        )
        for shift in starting:
            server = await db.get(Server, shift.server_id)
            user = await db.get(User, shift.user_id)
            if server is not None and user is not None:
                detail = f"{server.name} 值班开始"
                if shift.note:
                    detail = f"{detail}：{shift.note}"
                notifications.create(
                    db,
                    shift.user_id,
                    "oncall_handoff",
                    "server",
                    shift.server_id,
                    title="值班开始",
                    body=detail,
                )
                sent += 1
            shift.start_notified_at = now

        ending = list(
            (
                await db.scalars(
                    select(ServerOncallShift).where(
                        ServerOncallShift.ends_at <= now,
                        ServerOncallShift.end_notified_at.is_(None),
                    )
                )
            ).all()
        )
        handed_off: set[str] = set()
        for shift in ending:
            server = await db.get(Server, shift.server_id)
            user = await db.get(User, shift.user_id)
            if server is not None and user is not None:
                notifications.create(
                    db,
                    shift.user_id,
                    "oncall_handoff",
                    "server",
                    shift.server_id,
                    title="值班结束",
                    body=f"{server.name} 轮班已结束",
                )
                sent += 1
            shift.end_notified_at = now
            await db.flush()
            if server is None or server.id in handed_off:
                continue
            next_id, note, _source = await oncall.resolve(db, server, now)
            if next_id and next_id != shift.user_id:
                handed_off.add(server.id)
                detail = f"{server.name} 已交接给你"
                if note:
                    detail = f"{detail}：{note}"
                notifications.create(
                    db,
                    next_id,
                    "oncall_handoff",
                    "server",
                    server.id,
                    title="值班交接",
                    body=detail,
                )
                sent += 1
        await db.commit()
    return sent


async def _run_forever() -> None:
    while True:
        try:
            await run_once()
        except Exception:  # noqa: BLE001
            log.exception("oncall handoff scan failed")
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

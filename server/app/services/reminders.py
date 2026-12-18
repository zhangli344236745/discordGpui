"""消息提醒：创建、列出、取消与后台到期投递。"""

from __future__ import annotations

import asyncio
import logging
from datetime import datetime, timedelta

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import SessionLocal, utcnow
from app.errors import bad_request, not_found
from app.ids import new_id
from app.models import (
    Channel,
    DmChannel,
    DmMessage,
    GroupDm,
    GroupDmMember,
    GroupDmMessage,
    Message,
    MessageReminder,
    User,
)
from app.services import notifications
from app.services.permissions import effective_permissions

log = logging.getLogger("server.reminders")
SCAN_SECONDS = 10
MAX_MINUTES = 7 * 24 * 60


def _iso(value: datetime | None) -> str | None:
    return value.isoformat().replace("+00:00", "Z") if value else None


def _preview(content: str, msg_type: str, payload: dict | None = None) -> str:
    text = content.strip()
    if msg_type == "voice":
        data = payload or {}
        duration = int(data.get("duration_ms") or 0) // 1000
        detail = f"语音 {duration // 60}:{duration % 60:02d}"
        transcript = str(data.get("transcript") or "").strip()
        tags = [str(tag) for tag in data.get("tags") or []]
        if tags:
            detail += " " + " ".join(f"#{tag}" for tag in tags)
        if transcript:
            detail += f" · {transcript[:120]}"
        return detail[:160]
    if not text:
        return f"[{msg_type}]" if msg_type != "text" else "[空消息]"
    return text[:160]


async def _resolve(
    db: AsyncSession, user: User, kind: str, message_id: str
) -> tuple[str, str, str]:
    """返回 (scope_id, title, body)。"""
    if kind == "channel":
        message = await db.get(Message, message_id)
        if message is None or message.deleted_at is not None:
            raise not_found("消息")
        channel = await db.get(Channel, message.channel_id)
        if channel is None:
            raise not_found("频道")
        perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
        if "VIEW_CHANNEL" not in perms:
            raise not_found("消息")
        author = await db.get(User, message.author_id)
        prefix = f"{author.display_name}: " if author else ""
        return (
            channel.id,
            f"#{channel.name}",
            (prefix + _preview(message.content, message.msg_type, message.payload))[
                :300
            ],
        )
    if kind == "dm":
        message = await db.get(DmMessage, message_id)
        if message is None or message.deleted_at is not None:
            raise not_found("消息")
        dm = await db.get(DmChannel, message.dm_id)
        if dm is None or user.id not in (dm.user_a, dm.user_b):
            raise not_found("消息")
        partner_id = dm.user_b if dm.user_a == user.id else dm.user_a
        partner = await db.get(User, partner_id)
        return (
            dm.id,
            partner.display_name if partner else "私信",
            _preview(message.content, message.msg_type),
        )
    if kind == "group":
        message = await db.get(GroupDmMessage, message_id)
        if message is None or message.deleted_at is not None:
            raise not_found("消息")
        member = await db.get(GroupDmMember, (message.group_id, user.id))
        if member is None:
            raise not_found("消息")
        group = await db.get(GroupDm, message.group_id)
        author = await db.get(User, message.author_id)
        prefix = f"{author.display_name}: " if author else ""
        return (
            message.group_id,
            (group.name.strip() if group and group.name.strip() else "群组私聊"),
            (prefix + _preview(message.content, message.msg_type, message.payload))[
                :300
            ],
        )
    raise bad_request("不支持的提醒类型", "kind")


def out(row: MessageReminder) -> dict:
    return {
        "id": row.id,
        "kind": row.kind,
        "message_id": row.message_id,
        "scope_id": row.scope_id,
        "title": row.title,
        "body": row.body,
        "remind_at": _iso(row.remind_at),
        "created_at": _iso(row.created_at),
    }


async def create(
    db: AsyncSession, user: User, kind: str, message_id: str, minutes: int
) -> dict:
    if minutes < 1 or minutes > MAX_MINUTES:
        raise bad_request("提醒时间需在 1 分钟到 7 天之间", "minutes")
    scope_id, title, body = await _resolve(db, user, kind, message_id)
    row = MessageReminder(
        id=new_id(),
        user_id=user.id,
        kind=kind,
        message_id=message_id,
        scope_id=scope_id,
        title=title[:190],
        body=body,
        remind_at=utcnow() + timedelta(minutes=minutes),
    )
    db.add(row)
    await db.commit()
    return out(row)


async def list_pending(
    db: AsyncSession, user_id: str, message_id: str | None = None
) -> list[dict]:
    stmt = select(MessageReminder).where(
        MessageReminder.user_id == user_id,
        MessageReminder.sent_at.is_(None),
        MessageReminder.canceled_at.is_(None),
    )
    if message_id:
        stmt = stmt.where(MessageReminder.message_id == message_id)
    rows = (
        await db.scalars(stmt.order_by(MessageReminder.remind_at.asc()).limit(100))
    ).all()
    return [out(row) for row in rows]


async def cancel(db: AsyncSession, user_id: str, reminder_id: str) -> None:
    row = await db.get(MessageReminder, reminder_id)
    if row is None or row.user_id != user_id:
        raise not_found("提醒")
    if row.sent_at is None and row.canceled_at is None:
        row.canceled_at = utcnow()
        await db.commit()


async def deliver_due(db: AsyncSession, now: datetime | None = None) -> int:
    """投递到期提醒；幂等标记 sent_at，返回投递数量。"""
    moment = now or utcnow()
    rows = (
        await db.scalars(
            select(MessageReminder)
            .where(
                MessageReminder.remind_at <= moment,
                MessageReminder.sent_at.is_(None),
                MessageReminder.canceled_at.is_(None),
            )
            .order_by(MessageReminder.remind_at.asc())
            .limit(100)
        )
    ).all()
    for row in rows:
        notifications.create(
            db,
            row.user_id,
            "reminder",
            "reminder",
            f"{row.kind}:{row.scope_id}:{row.message_id}",
            title=f"提醒：{row.title}",
            body=row.body,
        )
        row.sent_at = moment
    if rows:
        await db.commit()
    return len(rows)


async def _run_forever() -> None:
    while True:
        try:
            async with SessionLocal() as db:
                await deliver_due(db)
        except Exception:  # noqa: BLE001 - 后台任务不能因单次失败退出
            log.exception("reminder scan failed")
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

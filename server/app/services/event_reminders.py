"""服务器活动开始提醒：扫描已报名且在提醒窗口内的活动并投递通知。"""

from __future__ import annotations

import asyncio
import logging
from datetime import UTC, datetime, timedelta

from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import SessionLocal, utcnow
from app.models import Channel, EventRsvp, ServerEvent
from app.services import notifications

log = logging.getLogger("server.event_reminders")
SCAN_SECONDS = 30


def _aware(value: datetime) -> datetime:
    return value.replace(tzinfo=UTC) if value.tzinfo is None else value


async def deliver_due(db: AsyncSession, now: datetime | None = None) -> int:
    """投递到期的活动提醒；幂等标记 reminded_at，返回投递数量。"""
    moment = now or utcnow()
    rows = (
        await db.execute(
            select(EventRsvp, ServerEvent)
            .join(ServerEvent, ServerEvent.id == EventRsvp.event_id)
            .where(
                EventRsvp.reminded_at.is_(None),
                EventRsvp.reminder_minutes > 0,
                ServerEvent.starts_at <= moment + timedelta(days=2),
            )
            .order_by(ServerEvent.starts_at)
            .limit(200)
        )
    ).all()
    sent = 0
    fallback_channels: dict[str, str | None] = {}
    for rsvp, event in rows:
        starts = _aware(event.starts_at)
        ends = starts + timedelta(minutes=event.duration_minutes)
        remind_at = starts - timedelta(minutes=rsvp.reminder_minutes)
        if moment < remind_at:
            continue
        rsvp.reminded_at = moment
        if moment > ends:
            continue
        channel_id = event.channel_id
        if channel_id is None:
            if event.server_id not in fallback_channels:
                fallback_channels[event.server_id] = await db.scalar(
                    select(Channel.id)
                    .where(Channel.server_id == event.server_id)
                    .order_by(Channel.position)
                    .limit(1)
                )
            channel_id = fallback_channels[event.server_id]
        if channel_id is None:
            continue
        notifications.create(
            db,
            rsvp.user_id,
            "reminder",
            "channel",
            channel_id,
            title=f"活动提醒：{event.title}",
            body=f"活动将在 {rsvp.reminder_minutes} 分钟内开始。",
        )
        sent += 1
    if rows:
        await db.commit()
    return sent


async def deliver_started(db: AsyncSession, now: datetime | None = None) -> int:
    """活动开始后为已报名成员投递一次开始通知。"""
    moment = now or utcnow()
    rows = (
        await db.execute(
            select(EventRsvp, ServerEvent)
            .join(ServerEvent, ServerEvent.id == EventRsvp.event_id)
            .where(
                EventRsvp.start_notified_at.is_(None),
                ServerEvent.starts_at <= moment,
                ServerEvent.starts_at >= moment - timedelta(days=1),
            )
            .order_by(ServerEvent.starts_at)
            .limit(200)
        )
    ).all()
    sent = 0
    fallback_channels: dict[str, str | None] = {}
    for rsvp, event in rows:
        starts = _aware(event.starts_at)
        ends = starts + timedelta(minutes=event.duration_minutes)
        rsvp.start_notified_at = moment
        if moment > ends:
            continue
        channel_id = event.channel_id
        if channel_id is None:
            if event.server_id not in fallback_channels:
                fallback_channels[event.server_id] = await db.scalar(
                    select(Channel.id)
                    .where(Channel.server_id == event.server_id)
                    .order_by(Channel.position)
                    .limit(1)
                )
            channel_id = fallback_channels[event.server_id]
        if channel_id is None:
            continue
        notifications.create(
            db,
            rsvp.user_id,
            "reminder",
            "channel",
            channel_id,
            title=f"活动已开始：{event.title}",
            body="活动已经开始，点击前往。",
        )
        sent += 1
    if rows:
        await db.commit()
    return sent


async def deliver_ended(db: AsyncSession, now: datetime | None = None) -> int:
    """活动结束后为报名成员投递一次回顾通知。"""
    moment = now or utcnow()
    rows = (
        await db.execute(
            select(EventRsvp, ServerEvent)
            .join(ServerEvent, ServerEvent.id == EventRsvp.event_id)
            .where(
                EventRsvp.end_notified_at.is_(None),
                ServerEvent.starts_at <= moment,
                ServerEvent.starts_at >= moment - timedelta(days=2),
            )
            .order_by(ServerEvent.starts_at)
            .limit(300)
        )
    ).all()
    ended = [
        (rsvp, event)
        for rsvp, event in rows
        if moment > _aware(event.starts_at) + timedelta(minutes=event.duration_minutes)
    ]
    if not ended:
        return 0
    event_ids = list({event.id for _, event in ended})
    counts = dict(
        (
            await db.execute(
                select(EventRsvp.event_id, func.count())
                .where(
                    EventRsvp.event_id.in_(event_ids),
                    EventRsvp.checked_in_at.is_not(None),
                )
                .group_by(EventRsvp.event_id)
            )
        ).all()
    )
    totals = dict(
        (
            await db.execute(
                select(EventRsvp.event_id, func.count())
                .where(EventRsvp.event_id.in_(event_ids))
                .group_by(EventRsvp.event_id)
            )
        ).all()
    )
    sent = 0
    fallback_channels: dict[str, str | None] = {}
    for rsvp, event in ended:
        rsvp.end_notified_at = moment
        channel_id = event.channel_id
        if channel_id is None:
            if event.server_id not in fallback_channels:
                fallback_channels[event.server_id] = await db.scalar(
                    select(Channel.id)
                    .where(Channel.server_id == event.server_id)
                    .order_by(Channel.position)
                    .limit(1)
                )
            channel_id = fallback_channels[event.server_id]
        if channel_id is None:
            continue
        notifications.create(
            db,
            rsvp.user_id,
            "reminder",
            "channel",
            channel_id,
            title=f"活动回顾：{event.title}",
            body=(
                f"报名 {totals.get(event.id, 0)} 人 · "
                f"签到 {counts.get(event.id, 0)} 人"
            ),
        )
        sent += 1
    await db.commit()
    return sent


async def _run_forever() -> None:
    while True:
        try:
            async with SessionLocal() as db:
                await deliver_due(db)
                await deliver_started(db)
                await deliver_ended(db)
        except Exception:  # noqa: BLE001 - 后台任务不能因单次失败退出
            log.exception("event reminder scan failed")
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

"""私信语音/视频呼叫状态机。"""

from __future__ import annotations

import asyncio
import contextlib
import logging
from datetime import UTC, datetime, timedelta

from sqlalchemy import or_, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import SessionLocal
from app.ids import new_id
from app.models import (
    CallSession,
    DmChannel,
    DmMessage,
    GroupCall,
    GroupCallInvite,
    GroupDm,
    User,
)
from app.realtime import outbox
from app.realtime.events import Event
from app.services import dm as dm_service
from app.services import notifications
from app.services.dm import iso

log = logging.getLogger("server.calls")

ACTIVE_STATES = ("ringing", "active")


def call_out(call: CallSession) -> dict:
    return {
        "id": call.id,
        "dm_id": call.dm_id,
        "kind": call.kind,
        "state": call.state,
        "outcome": call.outcome,
        "caller_id": call.caller_id,
        "callee_id": call.callee_id,
        "room": f"dm:{call.id}",
        "created_at": iso(call.created_at),
        "ended_at": iso(call.ended_at),
    }


async def post_call_summary(db: AsyncSession, call: CallSession) -> None:
    """把已结束/拒绝/超时的通话写成私信里的 call 卡片；同一通话只写一次。"""
    nonce = f"call-summary:{call.id}"
    existing = await db.scalar(select(DmMessage).where(DmMessage.client_nonce == nonce))
    if existing is not None:
        return
    ended = call.ended_at or datetime.now(UTC)
    duration = 0
    if call.created_at is not None:
        try:
            duration = int(max(0.0, (ended - call.created_at).total_seconds()))
        except TypeError:
            duration = 0
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([call.caller_id, call.callee_id]))
            )
        ).all()
    }
    participant_duration = duration if call.outcome in {"accepted", "hangup"} else 0
    participants = [
        {
            "id": uid,
            "name": users[uid].display_name if uid in users else "已注销用户",
            "color": users[uid].avatar_color if uid in users else 0x808080,
            "duration_secs": participant_duration,
        }
        for uid in (call.caller_id, call.callee_id)
    ]
    label = "视频通话" if call.kind == "video" else "语音通话"
    message = DmMessage(
        id=new_id(),
        dm_id=call.dm_id,
        author_id=call.caller_id,
        content=label,
        msg_type="call",
        payload={
            "call_id": call.id,
            "kind": call.kind,
            "outcome": call.outcome,
            "duration_secs": duration,
            "participants": participants,
        },
        client_nonce=nonce,
    )
    db.add(message)
    await db.flush()
    dm = await db.get(DmChannel, call.dm_id)
    if dm is not None:
        dm.last_message_id = message.id
    data = await dm_service.message_out(db, message)
    for recipient in (
        (dm.user_a, dm.user_b)
        if dm is not None
        else (call.caller_id, call.callee_id)
    ):
        outbox.queue(db, "user", recipient, Event.MESSAGE_CREATE, data)


async def active_call(db: AsyncSession, dm_id: str) -> CallSession | None:
    return await db.scalar(
        select(CallSession)
        .where(CallSession.dm_id == dm_id, CallSession.state.in_(ACTIVE_STATES))
        .order_by(CallSession.created_at.desc())
        .limit(1)
    )


async def expire_ringing(now: datetime | None = None) -> int:
    """把超过 60 s 仍在响铃的呼叫置为超时结束，并通知双方。"""
    now = now or datetime.now(UTC)
    cutoff = now - timedelta(seconds=settings.call_ring_timeout_seconds)
    expired = 0
    async with SessionLocal() as db:
        rows = list(
            (await db.scalars(select(CallSession).where(CallSession.state == "ringing"))).all()
        )
        for call in rows:
            created = call.created_at
            if created.tzinfo is None:
                created = created.replace(tzinfo=UTC)
            if created >= cutoff:
                continue
            call.state = "ended"
            call.outcome = "timeout"
            call.ended_at = now
            await post_call_summary(db, call)
            caller = await db.get(User, call.caller_id)
            label = "视频通话" if call.kind == "video" else "语音通话"
            notifications.create(
                db,
                call.callee_id,
                "call",
                "dm",
                call.dm_id,
                title="未接来电",
                body=f"{caller.display_name if caller else '有人'} 的{label}",
                actor_id=call.caller_id,
            )
            payload = call_out(call)
            for user_id in (call.caller_id, call.callee_id):
                outbox.queue(db, "user", user_id, Event.CALL_END, payload)
            expired += 1
        if expired:
            await db.commit()
    return expired


async def expire_group_call_invites(now: datetime | None = None) -> int:
    """把超时未响应的群组通话邀请标记为 timeout，并给被邀请人发送未接通知。"""
    now = now or datetime.now(UTC)
    cutoff = now - timedelta(seconds=settings.group_call_invite_timeout_seconds)
    expired = 0
    async with SessionLocal() as db:
        invites = list(
            (
                await db.scalars(
                    select(GroupCallInvite).where(GroupCallInvite.state == "pending")
                )
            ).all()
        )
        for invite in invites:
            created = invite.created_at
            if created.tzinfo is None:
                created = created.replace(tzinfo=UTC)
            if created >= cutoff:
                continue
            invite.state = "timeout"
            invite.responded_at = now
            call = await db.get(GroupCall, invite.call_id)
            group = await db.get(GroupDm, call.group_id) if call is not None else None
            if call is not None and group is not None:
                starter = await db.get(User, call.started_by)
                label = "群组视频通话" if call.kind == "video" else "群组语音通话"
                notifications.create(
                    db,
                    invite.user_id,
                    "call",
                    "group",
                    group.id,
                    title="未接群组通话",
                    body=(
                        f"{group.name or '群组'} · "
                        f"{starter.display_name if starter else '有人'} 的{label}"
                    ),
                    actor_id=call.started_by,
                )
            expired += 1
        if expired:
            await db.commit()
    return expired


async def _watchdog() -> None:
    while True:
        try:
            await expire_ringing()
            await expire_group_call_invites()
        except asyncio.CancelledError:
            raise
        except Exception:  # pragma: no cover
            log.exception("call watchdog failed")
        await asyncio.sleep(settings.call_watchdog_interval_seconds)


def start() -> asyncio.Task:
    return asyncio.create_task(_watchdog())


async def stop(task: asyncio.Task) -> None:
    task.cancel()
    with contextlib.suppress(asyncio.CancelledError):
        await task


def other_party(call: CallSession, user_id: str) -> str:
    return call.callee_id if call.caller_id == user_id else call.caller_id


def is_participant(call: CallSession, user_id: str) -> bool:
    return user_id in (call.caller_id, call.callee_id)


def find_for_participant_stmt(dm_id: str, user_id: str):  # noqa: ANN201
    return (
        select(CallSession)
        .where(
            CallSession.dm_id == dm_id,
            or_(CallSession.caller_id == user_id, CallSession.callee_id == user_id),
            CallSession.state.in_(ACTIVE_STATES),
        )
        .order_by(CallSession.created_at.desc())
        .limit(1)
    )

"""私信语音/视频呼叫端点。房间内音频由 LiveKit 负责，这里只管状态与 token。"""

from fastapi import APIRouter, Depends
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db, utcnow
from app.deps import current_user
from app.errors import conflict, forbidden, not_found
from app.ids import new_id
from app.livekit import token as livekit_token
from app.models import CallSession, DmChannel, DmMessage, User
from app.realtime import outbox
from app.realtime.events import Event
from app.schemas.dm import CallIn
from app.services import calls, social
from app.services import dm as dm_service

router = APIRouter(tags=["calls"])


def _token_for(call: CallSession, user: User) -> str:
    return livekit_token.build_token(user.id, user.display_name, livekit_token.dm_room(call.id))


async def _post_call_summary(db: AsyncSession, call: CallSession) -> None:
    """把已结束/拒绝的通话写成私信里的 call 卡片；同一通话只写一次。"""
    nonce = f"call-summary:{call.id}"
    existing = await db.scalar(select(DmMessage).where(DmMessage.client_nonce == nonce))
    if existing is not None:
        return
    ended = call.ended_at or utcnow()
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
    participants = [
        {
            "id": uid,
            "name": users[uid].display_name if uid in users else "已注销用户",
            "color": users[uid].avatar_color if uid in users else 0x808080,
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
    for recipient in (dm.user_a, dm.user_b) if dm is not None else (call.caller_id, call.callee_id):
        outbox.queue(db, "user", recipient, Event.MESSAGE_CREATE, data)


def _ring_payload(call: CallSession, caller: User) -> dict:
    data = calls.call_out(call)
    data["caller"] = {
        "id": caller.id,
        "display_name": caller.display_name,
        "avatar_color": caller.avatar_color,
    }
    return data


@router.post("/dms/{dm_id}/call")
async def start_call(
    dm_id: str,
    body: CallIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    dm = await dm_service.require_dm(db, dm_id, user.id)
    partner_id = dm_service.partner_id(dm, user.id)
    if await social.blocked(db, user.id, partner_id):
        raise forbidden("DIRECT_MESSAGE")

    await calls.expire_ringing()
    existing = await calls.active_call(db, dm.id)
    if existing is not None:
        if existing.state == "ringing" and existing.caller_id == user.id:
            return {
                **calls.call_out(existing),
                "token": _token_for(existing, user),
                "url": settings.livekit_url,
            }
        raise conflict("当前会话已有进行中的通话", "state")

    call = CallSession(
        dm_id=dm.id,
        kind=body.kind,
        state="ringing",
        outcome="",
        caller_id=user.id,
        callee_id=partner_id,
    )
    db.add(call)
    await db.flush()
    outbox.queue(db, "user", partner_id, Event.CALL_RING, _ring_payload(call, user))
    await db.commit()
    return {**calls.call_out(call), "token": _token_for(call, user), "url": settings.livekit_url}


@router.post("/dms/{dm_id}/call/accept")
async def accept_call(
    dm_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    await dm_service.require_dm(db, dm_id, user.id)
    await calls.expire_ringing()
    call = await db.scalar(
        select(CallSession)
        .where(
            CallSession.dm_id == dm_id,
            CallSession.callee_id == user.id,
            CallSession.state == "ringing",
        )
        .order_by(CallSession.created_at.desc())
        .limit(1)
    )
    if call is None:
        raise conflict("没有待接听的呼叫", "state")

    call.state = "active"
    call.outcome = "accepted"
    payload = calls.call_out(call)
    outbox.queue(db, "user", call.caller_id, Event.CALL_ACCEPT, payload)
    await db.commit()
    return {**payload, "token": _token_for(call, user), "url": settings.livekit_url}


@router.post("/dms/{dm_id}/call/decline")
async def decline_call(
    dm_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    await dm_service.require_dm(db, dm_id, user.id)
    call = await db.scalar(
        select(CallSession)
        .where(
            CallSession.dm_id == dm_id,
            CallSession.callee_id == user.id,
            CallSession.state == "ringing",
        )
        .order_by(CallSession.created_at.desc())
        .limit(1)
    )
    if call is None:
        raise conflict("没有待接听的呼叫", "state")
    call.state = "ended"
    call.outcome = "declined"
    call.ended_at = utcnow()
    await _post_call_summary(db, call)
    payload = calls.call_out(call)
    outbox.queue(db, "user", call.caller_id, Event.CALL_DECLINE, payload)
    await db.commit()
    return payload


@router.post("/dms/{dm_id}/call/hangup")
async def hangup_call(
    dm_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    await dm_service.require_dm(db, dm_id, user.id)
    call = await db.scalar(calls.find_for_participant_stmt(dm_id, user.id))
    if call is None:
        ended = await db.scalar(
            select(CallSession)
            .where(
                CallSession.dm_id == dm_id,
                CallSession.state == "ended",
                (CallSession.caller_id == user.id) | (CallSession.callee_id == user.id),
            )
            .order_by(CallSession.created_at.desc())
            .limit(1)
        )
        if ended is not None:
            return calls.call_out(ended)
        raise not_found("通话")

    call.state = "ended"
    call.outcome = "hangup"
    call.ended_at = utcnow()
    await _post_call_summary(db, call)
    payload = calls.call_out(call)
    outbox.queue(db, "user", calls.other_party(call, user.id), Event.CALL_END, payload)
    await db.commit()
    return payload


__all__ = ["router"]

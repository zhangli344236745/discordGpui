"""语音消息转录：频道、私信与群组共用同一个消息 ID 入口。"""

from __future__ import annotations

import asyncio

from fastapi import APIRouter, Depends
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import current_user
from app.errors import ApiError, ErrorCode, not_found
from app.models import Attachment, Channel, DmChannel, DmMessage, GroupDmMessage, Message, User
from app.realtime import outbox
from app.realtime.bus import bus
from app.realtime.events import Event
from app.services import dm as dm_service
from app.services import transcription
from app.services.permissions import effective_permissions
from app.services.storage import storage

router = APIRouter(tags=["transcription"])


async def _voice_attachment(db: AsyncSession, message_id: str) -> Attachment:
    attachment = await db.scalar(
        select(Attachment).where(Attachment.message_id == message_id).limit(1)
    )
    if attachment is None:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "消息没有音频附件", "message_id")
    return attachment


async def _transcribe(db: AsyncSession, message: object, message_id: str) -> str:
    payload = dict(getattr(message, "payload", None) or {})
    cached = str(payload.get("transcript") or "").strip()
    if cached:
        return cached
    if getattr(message, "msg_type", "") != "voice":
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "不是语音消息", "message_id")
    attachment = await _voice_attachment(db, message_id)
    data = await asyncio.to_thread(storage.read, attachment.storage_key)
    if data is None:
        raise not_found("音频文件")
    try:
        text = await transcription.transcribe_audio(data, attachment.filename, attachment.mime)
    except transcription.TranscriptionUnavailable:
        raise ApiError(
            501,
            ErrorCode.NOT_IMPLEMENTED,
            "未配置语音转录服务（STT_BASE_URL / STT_API_KEY）",
            "transcription",
        ) from None
    except transcription.TranscriptionFailed as error:
        raise ApiError(502, "UPSTREAM_ERROR", f"转录失败：{error}", "transcription") from None
    payload["transcript"] = text
    payload["transcript_at"] = utcnow().isoformat()
    message.payload = payload
    return text


@router.post("/messages/{message_id}/transcribe")
async def transcribe_message(
    message_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    channel_message = await db.get(Message, message_id)
    if channel_message is not None and channel_message.deleted_at is None:
        channel = await db.get(Channel, channel_message.channel_id)
        if channel is None:
            raise not_found("消息")
        perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
        if "VIEW_CHANNEL" not in perms:
            raise not_found("消息")
        text = await _transcribe(db, channel_message, channel_message.id)
        from app.api.v1.messages import serialize

        data = (await serialize(db, [channel_message], user.id))[0].model_dump()
        data["server_id"] = channel.server_id
        await db.commit()
        await bus.to_server(
            channel.server_id,
            Event.MESSAGE_UPDATE,
            {"message": data, "channel_id": channel.id},
        )
        return {"message_id": message_id, "transcript": text}

    dm_message = await db.get(DmMessage, message_id)
    if dm_message is not None and dm_message.deleted_at is None:
        dm = await db.get(DmChannel, dm_message.dm_id)
        if dm is None or user.id not in (dm.user_a, dm.user_b):
            raise not_found("消息")
        text = await _transcribe(db, dm_message, dm_message.id)
        data = await dm_service.message_out(db, dm_message)
        for recipient in (dm.user_a, dm.user_b):
            outbox.queue(db, "user", recipient, Event.MESSAGE_UPDATE, data)
        await db.commit()
        return {"message_id": message_id, "transcript": text}

    group_message = await db.get(GroupDmMessage, message_id)
    if group_message is not None and group_message.deleted_at is None:
        from app.api.v1.group_dms import _members, _messages_out, _require_group

        group = await _require_group(db, group_message.group_id, user.id)
        text = await _transcribe(db, group_message, group_message.id)
        data = (await _messages_out(db, [group_message], user.id))[0]
        for member in await _members(db, group.id):
            outbox.queue(
                db,
                "user",
                member.id,
                Event.GROUP_DM_MESSAGE_UPDATE,
                {"message": data, "group_id": group.id},
            )
        await db.commit()
        return {"message_id": message_id, "transcript": text}

    raise not_found("消息")

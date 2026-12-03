"""消息翻译：频道、私信与群组共用消息 ID 入口。"""

from __future__ import annotations

from fastapi import APIRouter, Depends
from pydantic import BaseModel, Field
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db
from app.deps import current_user
from app.errors import ApiError, ErrorCode, not_found
from app.models import Channel, DmChannel, DmMessage, GroupDmMessage, Message, User
from app.realtime import outbox
from app.realtime.bus import bus
from app.realtime.events import Event
from app.services import dm as dm_service
from app.services import translation
from app.services.permissions import effective_permissions

router = APIRouter(tags=["translation"])


class TranslateIn(BaseModel):
    target: str = Field(min_length=2, max_length=10)


async def _translate(db: AsyncSession, message: object, target: str) -> str:
    content = str(getattr(message, "content", "") or "").strip()
    if not content:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "消息没有可翻译文本", "message_id")
    payload = dict(getattr(message, "payload", None) or {})
    cached = payload.get("translation")
    if isinstance(cached, dict) and cached.get("lang") == target and cached.get("text"):
        return str(cached["text"])
    try:
        text = await translation.translate_text(content, target)
    except translation.TranslationUnavailable:
        raise ApiError(
            501,
            ErrorCode.NOT_IMPLEMENTED,
            "未配置消息翻译服务（TRANSLATE_BASE_URL / TRANSLATE_API_KEY）",
            "translation",
        ) from None
    except translation.TranslationFailed as error:
        raise ApiError(502, "UPSTREAM_ERROR", f"翻译失败：{error}", "translation") from None
    payload["translation"] = {"lang": target, "text": text}
    message.payload = payload
    return text


@router.post("/messages/{message_id}/translate")
async def translate_message(
    message_id: str,
    body: TranslateIn,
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
        text = await _translate(db, channel_message, body.target)
        from app.api.v1.messages import serialize

        data = (await serialize(db, [channel_message], user.id))[0].model_dump()
        data["server_id"] = channel.server_id
        await db.commit()
        await bus.to_server(
            channel.server_id,
            Event.MESSAGE_UPDATE,
            {"message": data, "channel_id": channel.id},
        )
        return {"message_id": message_id, "target": body.target, "translation": text}

    dm_message = await db.get(DmMessage, message_id)
    if dm_message is not None and dm_message.deleted_at is None:
        dm = await db.get(DmChannel, dm_message.dm_id)
        if dm is None or user.id not in (dm.user_a, dm.user_b):
            raise not_found("消息")
        text = await _translate(db, dm_message, body.target)
        data = await dm_service.message_out(db, dm_message)
        for recipient in (dm.user_a, dm.user_b):
            outbox.queue(db, "user", recipient, Event.MESSAGE_UPDATE, data)
        await db.commit()
        return {"message_id": message_id, "target": body.target, "translation": text}

    group_message = await db.get(GroupDmMessage, message_id)
    if group_message is not None and group_message.deleted_at is None:
        from app.api.v1.group_dms import _members, _messages_out, _require_group

        group = await _require_group(db, group_message.group_id, user.id)
        text = await _translate(db, group_message, body.target)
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
        return {"message_id": message_id, "target": body.target, "translation": text}

    raise not_found("消息")

"""服务器音板：短音频上传、列表与删除。"""

import asyncio

from fastapi import APIRouter, Depends, status
from pydantic import BaseModel, Field
from sqlalchemy import select
from sqlalchemy.exc import IntegrityError
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db
from app.deps import ChannelContext, ServerContext, channel_context, server_context
from app.errors import bad_request, conflict, not_found
from app.ids import new_id
from app.models import Attachment, SoundboardSound
from app.services import audit
from app.services.storage import storage

router = APIRouter(tags=["soundboard"])

MAX_BYTES = 2 * 1024 * 1024


class SoundCreate(BaseModel):
    name: str = Field(min_length=1, max_length=32)
    attachment_id: str = Field(min_length=1, max_length=24)


def _out(row: SoundboardSound, attachment: Attachment) -> dict:
    return {
        "id": row.id,
        "name": row.name,
        "url": storage.url_for(attachment.storage_key),
        "mime": attachment.mime,
        "size": attachment.size,
        "created_at": row.created_at.isoformat().replace("+00:00", "Z"),
    }


async def _rows(db: AsyncSession, server_id: str) -> list[dict]:
    rows = (
        await db.execute(
            select(SoundboardSound, Attachment)
            .join(Attachment, Attachment.id == SoundboardSound.attachment_id)
            .where(SoundboardSound.server_id == server_id)
            .order_by(SoundboardSound.name)
        )
    ).all()
    return [_out(sound, attachment) for sound, attachment in rows]


@router.get("/servers/{server_id}/soundboard")
async def list_sounds(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    return await _rows(db, ctx.server.id)


@router.post(
    "/servers/{server_id}/soundboard", status_code=status.HTTP_201_CREATED
)
async def create_sound(
    body: SoundCreate,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_CHANNELS")
    attachment = await db.get(Attachment, body.attachment_id)
    if (
        attachment is None
        or attachment.owner_id != ctx.user.id
        or not attachment.uploaded
    ):
        raise not_found("上传文件")
    if not attachment.mime.startswith("audio/"):
        raise bad_request("音效必须是音频文件", "attachment_id")
    if attachment.size > MAX_BYTES:
        raise bad_request("音效不能超过 2MB", "attachment_id")

    sound = SoundboardSound(
        id=new_id(),
        server_id=ctx.server.id,
        name=body.name.strip(),
        attachment_id=attachment.id,
        uploader_id=ctx.user.id,
    )
    db.add(sound)
    try:
        await db.commit()
    except IntegrityError:
        await db.rollback()
        raise conflict("同名音效已存在", "name") from None
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"上传了音板音效 / {sound.name}",
    )
    await db.commit()
    return _out(sound, attachment)


@router.post("/channels/{channel_id}/soundboard/{sound_id}/play")
async def play_sound(
    sound_id: str,
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if ctx.channel.kind not in {"voice", "stage"}:
        raise not_found("语音频道")
    ctx.require("CONNECT_VOICE")
    ctx.require("USE_SOUNDBOARD")
    sound = await db.get(SoundboardSound, sound_id)
    if sound is None or sound.server_id != ctx.server.id:
        raise not_found("音效")
    attachment = await db.get(Attachment, sound.attachment_id)
    if attachment is None:
        raise not_found("音效")
    return _out(sound, attachment)


@router.delete(
    "/servers/{server_id}/soundboard/{sound_id}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def delete_sound(
    sound_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_CHANNELS")
    sound = await db.get(SoundboardSound, sound_id)
    if sound is None or sound.server_id != ctx.server.id:
        raise not_found("音效")
    attachment = await db.get(Attachment, sound.attachment_id)
    await db.delete(sound)
    await db.flush()
    if attachment is not None:
        await db.delete(attachment)
    await db.commit()
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"删除了音板音效 / {sound.name}",
    )
    await db.commit()
    if attachment is not None:
        await asyncio.to_thread(storage.delete, attachment.storage_key)


__all__ = ["router"]

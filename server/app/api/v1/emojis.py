"""服务器自定义表情：上传登记、列表与删除。

图片复用附件上传（客户端先上传到 `/uploads`，再用 attachment_id 登记），
服务端复制到表情专用 key，避免附件删除影响表情。
"""

from __future__ import annotations

import asyncio
from pathlib import Path

from fastapi import APIRouter, Depends, status
from pydantic import BaseModel, Field
from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db
from app.deps import ServerContext, server_context
from app.errors import bad_request, conflict, not_found, payload_too_large
from app.ids import new_id
from app.models import Attachment, ServerEmoji
from app.services import storage as storage_service

router = APIRouter(tags=["emojis"])

ALLOWED_MIME = {"image/png", "image/jpeg", "image/gif", "image/webp"}


class EmojiCreateIn(BaseModel):
    name: str = Field(min_length=2, max_length=32, pattern=r"^[a-z0-9_]+$")
    attachment_id: str = Field(min_length=1, max_length=24)


def _out(emoji: ServerEmoji) -> dict:
    return {
        "id": emoji.id,
        "name": emoji.name,
        "mime": emoji.mime,
        "size": emoji.size,
        "url": storage_service.storage.url_for(emoji.storage_key),
    }


@router.get("/servers/{server_id}/emojis")
async def list_emojis(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    rows = (
        await db.scalars(
            select(ServerEmoji)
            .where(ServerEmoji.server_id == ctx.server.id)
            .order_by(ServerEmoji.name)
        )
    ).all()
    return [_out(row) for row in rows]


@router.post(
    "/servers/{server_id}/emojis", status_code=status.HTTP_201_CREATED
)
async def create_emoji(
    body: EmojiCreateIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    if await db.scalar(
        select(ServerEmoji.id).where(
            ServerEmoji.server_id == ctx.server.id, ServerEmoji.name == body.name
        )
    ):
        raise conflict("同名表情已存在", "name")
    used = await db.scalar(
        select(func.count())
        .select_from(ServerEmoji)
        .where(ServerEmoji.server_id == ctx.server.id)
    )
    if int(used or 0) >= settings.emoji_limit:
        raise bad_request(f"表情数量已达上限（{settings.emoji_limit}）", "name")

    attachment = await db.get(Attachment, body.attachment_id)
    if attachment is None or attachment.owner_id != ctx.user.id or not attachment.uploaded:
        raise not_found("附件")
    if attachment.mime not in ALLOWED_MIME:
        raise bad_request("表情只支持 PNG / JPEG / GIF / WebP", "attachment_id")
    if attachment.size > settings.emoji_max_bytes:
        raise payload_too_large(f"表情不能超过 {settings.emoji_max_bytes // 1024}KB")
    data = await asyncio.to_thread(storage_service.storage.read, attachment.storage_key)
    if data is None:
        raise not_found("附件")
    emoji_id = new_id()
    suffix = Path(attachment.filename).suffix[:16] or ".png"
    storage_key = f"server/{ctx.server.id}/emojis/{emoji_id}{suffix}"
    await asyncio.to_thread(storage_service.storage.save, storage_key, data)
    emoji = ServerEmoji(
        id=emoji_id,
        server_id=ctx.server.id,
        name=body.name,
        uploader_id=ctx.user.id,
        storage_key=storage_key,
        mime=attachment.mime,
        size=len(data),
    )
    db.add(emoji)
    await db.commit()
    return _out(emoji)


@router.delete(
    "/servers/{server_id}/emojis/{emoji_id}", status_code=status.HTTP_204_NO_CONTENT
)
async def delete_emoji(
    emoji_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    emoji = await db.get(ServerEmoji, emoji_id)
    if emoji is None or emoji.server_id != ctx.server.id:
        raise not_found("表情")
    await db.delete(emoji)
    await db.commit()
    await asyncio.to_thread(storage_service.storage.delete, emoji.storage_key)


__all__ = ["router"]

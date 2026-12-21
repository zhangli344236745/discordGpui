"""定时消息：创建、列表与取消。投递由 services.scheduled_messages 扫描执行。"""

from datetime import UTC, datetime, timedelta
from typing import Literal

from fastapi import APIRouter, Depends, Query, status
from pydantic import BaseModel, Field
from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import current_user
from app.errors import ApiError, ErrorCode, forbidden, not_found
from app.ids import new_id
from app.models import Attachment, Channel, ScheduledMessage, User
from app.services import dm as dm_service
from app.services.permissions import effective_permissions

router = APIRouter(tags=["scheduled"])

MAX_PENDING = 50
MIN_DELAY_SECONDS = 10
MAX_DELAY_DAYS = 30


class ScheduledCreate(BaseModel):
    kind: Literal["channel", "dm", "group"]
    target_id: str = Field(min_length=1, max_length=24)
    content: str = Field(default="", max_length=4000)
    attachment_ids: list[str] = Field(default_factory=list, max_length=10)
    send_at: int


class ScheduledPatch(BaseModel):
    content: str | None = Field(default=None, max_length=4000)
    send_at: int | None = None


def _epoch(value: datetime) -> int:
    if value.tzinfo is None:
        value = value.replace(tzinfo=UTC)
    return int(value.timestamp())


def _out(row: ScheduledMessage) -> dict:
    return {
        "id": row.id,
        "kind": row.scope_type,
        "target_id": row.scope_id,
        "content": row.content,
        "attachment_ids": row.attachment_ids or [],
        "send_at": _epoch(row.send_at),
        "status": row.status,
        "error": row.error,
        "created_at": row.created_at.isoformat(),
    }


async def _validate_scope(
    db: AsyncSession, user: User, kind: str, target_id: str
) -> None:
    if kind == "channel":
        channel = await db.get(Channel, target_id)
        if channel is None:
            raise not_found("频道")
        perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
        if "VIEW_CHANNEL" not in perms:
            raise not_found("频道")
        if "SEND_MESSAGES" not in perms:
            raise forbidden("SEND_MESSAGES")
        if channel.kind != "text":
            raise ApiError(409, ErrorCode.CONFLICT, "该频道不接受消息", "kind")
        return
    if kind == "dm":
        await dm_service.require_dm(db, target_id, user.id)
        return
    # 群组：延迟导入，避免 API 模块初始化顺序问题。
    from app.api.v1.group_dms import _require_group

    await _require_group(db, target_id, user.id)


@router.post("/scheduled-messages", status_code=status.HTTP_201_CREATED)
async def create_scheduled_message(
    body: ScheduledCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    content = body.content.strip()
    if not content and not body.attachment_ids:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "消息不能为空", "content")
    if body.attachment_ids:
        ids = list(dict.fromkeys(body.attachment_ids))
        rows = list(
            (
                await db.scalars(
                    select(Attachment).where(
                        Attachment.id.in_(ids),
                        Attachment.owner_id == user.id,
                        Attachment.message_id.is_(None),
                    )
                )
            ).all()
        )
        if len(rows) != len(ids):
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, "附件无效或已发送", "attachment_ids")
        body.attachment_ids = ids
    now = utcnow()
    moment = datetime.fromtimestamp(body.send_at, UTC)
    if moment < now + timedelta(seconds=MIN_DELAY_SECONDS):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "发送时间至少需在 10 秒后", "send_at")
    if moment > now + timedelta(days=MAX_DELAY_DAYS):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "发送时间不能超过 30 天", "send_at")

    await _validate_scope(db, user, body.kind, body.target_id)
    pending = await db.scalar(
        select(func.count())
        .select_from(ScheduledMessage)
        .where(
            ScheduledMessage.author_id == user.id,
            ScheduledMessage.status == "pending",
        )
    )
    if (pending or 0) >= MAX_PENDING:
        raise ApiError(
            429,
            ErrorCode.RATE_LIMITED,
            f"待发送消息最多 {MAX_PENDING} 条",
            "send_at",
        )

    row = ScheduledMessage(
        id=new_id(),
        author_id=user.id,
        scope_type=body.kind,
        scope_id=body.target_id,
        content=content,
        attachment_ids=body.attachment_ids or None,
        send_at=moment,
        status="pending",
    )
    db.add(row)
    await db.commit()
    return _out(row)


@router.patch("/scheduled-messages/{message_id}")
async def patch_scheduled_message(
    message_id: str,
    body: ScheduledPatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    row = await db.get(ScheduledMessage, message_id)
    if row is None or row.author_id != user.id:
        raise not_found("定时消息")
    if row.status != "pending":
        raise ApiError(409, ErrorCode.CONFLICT, "定时消息已处理", "status")
    content = (row.content if body.content is None else body.content).strip()
    if not content and not (row.attachment_ids or []):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "消息不能为空", "content")
    if body.send_at is not None:
        now = utcnow()
        moment = datetime.fromtimestamp(body.send_at, UTC)
        if moment < now + timedelta(seconds=MIN_DELAY_SECONDS):
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, "发送时间至少需在 10 秒后", "send_at")
        if moment > now + timedelta(days=MAX_DELAY_DAYS):
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, "发送时间不能超过 30 天", "send_at")
        row.send_at = moment
    row.content = content
    await db.commit()
    return _out(row)


@router.get("/scheduled-messages")
async def list_scheduled_messages(
    kind: Literal["channel", "dm", "group"] = Query(...),
    target_id: str = Query(..., min_length=1, max_length=24),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    rows = list(
        (
            await db.scalars(
                select(ScheduledMessage)
                .where(
                    ScheduledMessage.author_id == user.id,
                    ScheduledMessage.scope_type == kind,
                    ScheduledMessage.scope_id == target_id,
                    ScheduledMessage.status == "pending",
                )
                .order_by(ScheduledMessage.send_at.asc())
                .limit(100)
            )
        ).all()
    )
    return {"items": [_out(row) for row in rows]}


@router.delete("/scheduled-messages/{message_id}", status_code=status.HTTP_204_NO_CONTENT)
async def cancel_scheduled_message(
    message_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    row = await db.get(ScheduledMessage, message_id)
    if row is None or row.author_id != user.id or row.status != "pending":
        raise not_found("定时消息")
    row.status = "canceled"
    await db.commit()

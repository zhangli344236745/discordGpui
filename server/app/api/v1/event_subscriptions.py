"""服务器事件订阅管理。"""

from __future__ import annotations

from fastapi import APIRouter, Depends, status
from pydantic import BaseModel, Field
from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db
from app.deps import ServerContext, server_context
from app.errors import ApiError, ErrorCode, not_found
from app.models import EventSubscription

router = APIRouter(tags=["event-subscriptions"])


class EventSubscriptionIn(BaseModel):
    url: str = Field(min_length=8, max_length=500)
    secret: str = Field(min_length=16, max_length=128)
    events: list[str] = Field(default_factory=list, max_length=20)
    active: bool = True


class EventSubscriptionPatch(BaseModel):
    url: str | None = Field(default=None, min_length=8, max_length=500)
    secret: str | None = Field(default=None, min_length=16, max_length=128)
    events: list[str] | None = Field(default=None, max_length=20)
    active: bool | None = None


def _out(row: EventSubscription) -> dict:
    return {
        "id": row.id,
        "server_id": row.server_id,
        "url": row.url,
        "secret": row.secret,
        "events": row.events or [],
        "active": row.active,
        "last_event_id": row.last_event_id,
        "last_status": row.last_status,
        "last_error": row.last_error,
        "last_delivery_at": row.last_delivery_at.isoformat()
        if row.last_delivery_at
        else None,
    }


def _validate_url(url: str) -> None:
    if not url.startswith(("http://", "https://")):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "URL 必须为 http/https", "url")


@router.get("/servers/{server_id}/event-subscriptions")
async def list_event_subscriptions(
    ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)
) -> dict:
    ctx.require("MANAGE_SERVER")
    rows = (
        await db.scalars(
            select(EventSubscription)
            .where(EventSubscription.server_id == ctx.server.id)
            .order_by(EventSubscription.created_at.desc())
        )
    ).all()
    return {"items": [_out(row) for row in rows]}


@router.post(
    "/servers/{server_id}/event-subscriptions",
    status_code=status.HTTP_201_CREATED,
)
async def create_event_subscription(
    body: EventSubscriptionIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    _validate_url(body.url)
    count = await db.scalar(
        select(func.count())
        .select_from(EventSubscription)
        .where(EventSubscription.server_id == ctx.server.id)
    )
    if (count or 0) >= 10:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "最多 10 个事件订阅", "url")
    row = EventSubscription(
        server_id=ctx.server.id,
        url=body.url.strip(),
        secret=body.secret,
        events=body.events or None,
        active=body.active,
        created_by=ctx.user.id,
    )
    db.add(row)
    await db.commit()
    return _out(row)


@router.patch("/servers/{server_id}/event-subscriptions/{subscription_id}")
async def patch_event_subscription(
    server_id: str,
    subscription_id: str,
    body: EventSubscriptionPatch,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    row = await db.get(EventSubscription, subscription_id)
    if row is None or row.server_id != ctx.server.id:
        raise not_found("事件订阅")
    if body.url is not None:
        _validate_url(body.url)
        row.url = body.url.strip()
    if body.secret is not None:
        row.secret = body.secret
    if body.events is not None:
        row.events = body.events or None
    if body.active is not None:
        row.active = body.active
    await db.commit()
    return _out(row)


@router.delete(
    "/servers/{server_id}/event-subscriptions/{subscription_id}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def delete_event_subscription(
    server_id: str,
    subscription_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    row = await db.get(EventSubscription, subscription_id)
    if row is None or row.server_id != ctx.server.id:
        raise not_found("事件订阅")
    await db.delete(row)
    await db.commit()

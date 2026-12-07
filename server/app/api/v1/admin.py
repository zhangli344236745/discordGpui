"""平台运营看板：用户、消息、服务器与审核概况。"""

from __future__ import annotations

from datetime import UTC, datetime, time, timedelta

from fastapi import APIRouter, Depends, Query
from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import platform_admin
from app.models import (
    Attachment,
    Channel,
    DmMessage,
    GroupDmMessage,
    Message,
    Report,
    Server,
    User,
)

router = APIRouter(tags=["admin"])


@router.get("/admin/overview")
async def admin_overview(
    days: int = Query(default=7, ge=1, le=90),
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> dict:
    now = utcnow()
    start_day = now.date() - timedelta(days=days - 1)
    cutoff = datetime.combine(start_day, time.min).replace(tzinfo=UTC)
    start = cutoff.replace(tzinfo=None)

    channel_rows = (
        await db.execute(
            select(Message.created_at, Message.author_id)
            .join(Channel, Channel.id == Message.channel_id)
            .where(Message.deleted_at.is_(None), Message.created_at >= start)
        )
    ).all()
    dm_rows = (
        await db.execute(
            select(DmMessage.created_at, DmMessage.author_id).where(
                DmMessage.deleted_at.is_(None), DmMessage.created_at >= start
            )
        )
    ).all()
    group_rows = (
        await db.execute(
            select(GroupDmMessage.created_at, GroupDmMessage.author_id).where(
                GroupDmMessage.deleted_at.is_(None), GroupDmMessage.created_at >= start
            )
        )
    ).all()

    authors: set[str] = set()
    per_day: dict[str, dict] = {}
    for created_at, author_id in [*channel_rows, *dm_rows, *group_rows]:
        authors.add(author_id)
        key = created_at.date().isoformat()
        bucket = per_day.setdefault(key, {"messages": 0, "authors": set()})
        bucket["messages"] += 1
        bucket["authors"].add(author_id)
    active_users = 0
    if authors:
        active_users = int(
            await db.scalar(
                select(func.count())
                .select_from(User)
                .where(User.id.in_(authors), User.is_bot.is_(False))
            )
            or 0
        )

    total_users = int(
        await db.scalar(select(func.count()).select_from(User).where(User.is_bot.is_(False)))
        or 0
    )
    new_users = int(
        await db.scalar(
            select(func.count())
            .select_from(User)
            .where(User.is_bot.is_(False), User.created_at >= start)
        )
        or 0
    )
    total_servers = int(
        await db.scalar(select(func.count()).select_from(Server)) or 0
    )
    public_servers = int(
        await db.scalar(
            select(func.count())
            .select_from(Server)
            .where(Server.is_public.is_(True), Server.discovery_status == "approved")
        )
        or 0
    )
    pending_reports = int(
        await db.scalar(
            select(func.count())
            .select_from(Report)
            .where(Report.status == "pending")
        )
        or 0
    )
    storage_bytes = int(
        await db.scalar(select(func.coalesce(func.sum(Attachment.size), 0))) or 0
    )

    top_rows = (
        await db.execute(
            select(Channel.server_id, func.count())
            .join(Message, Message.channel_id == Channel.id)
            .where(Message.deleted_at.is_(None), Message.created_at >= start)
            .group_by(Channel.server_id)
            .order_by(func.count().desc())
            .limit(10)
        )
    ).all()
    servers = {
        server.id: server.name
        for server in (
            await db.scalars(
                select(Server).where(Server.id.in_([row[0] for row in top_rows] or [""]))
            )
        ).all()
    }

    daily = []
    for offset in range(days):
        day = start_day + timedelta(days=offset)
        key = day.isoformat()
        bucket = per_day.get(key, {"messages": 0, "authors": set()})
        day_authors = bucket["authors"]
        day_active = 0
        if day_authors:
            day_active = int(
                await db.scalar(
                    select(func.count())
                    .select_from(User)
                    .where(User.id.in_(day_authors), User.is_bot.is_(False))
                )
                or 0
            )
        daily.append(
            {
                "date": key,
                "messages": bucket["messages"],
                "active_users": day_active,
            }
        )

    return {
        "days": days,
        "total_users": total_users,
        "new_users": new_users,
        "active_users": active_users,
        "total_servers": total_servers,
        "public_servers": public_servers,
        "pending_reports": pending_reports,
        "messages": sum(item["messages"] for item in daily),
        "storage_bytes": storage_bytes,
        "daily": daily,
        "top_servers": [
            {"server_id": server_id, "name": servers.get(server_id, "已删除服务器"), "messages": int(count)}
            for server_id, count in top_rows
        ],
    }

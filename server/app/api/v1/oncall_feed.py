"""只读值班日历订阅：/oncall/{token}.ics。"""

from datetime import datetime, timedelta

from fastapi import APIRouter, Depends, Response
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.models import Server, ServerOncallShift, User
from app.services import oncall as oncall_service

router = APIRouter(tags=["oncall"])

FEED_DAYS = 60


def _ics_time(value: datetime) -> str:
    value = oncall_service.as_utc(value)
    return value.strftime("%Y%m%dT%H%M%SZ")


def _escape(value: str) -> str:
    return (
        value.replace("\\", "\\\\")
        .replace(";", "\\;")
        .replace(",", "\\,")
        .replace("\n", "\\n")
    )


@router.get("/oncall/{token}.ics")
async def oncall_feed(token: str, db: AsyncSession = Depends(get_db)) -> Response:
    import hashlib

    digest = hashlib.sha256(token.encode()).hexdigest()
    server = await db.scalar(select(Server).where(Server.oncall_feed_token_hash == digest))
    if server is None:
        return Response(status_code=404)
    now = utcnow()
    until = now + timedelta(days=FEED_DAYS)
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift)
                .where(
                    ServerOncallShift.server_id == server.id,
                    ServerOncallShift.ends_at > now,
                    ServerOncallShift.starts_at < until,
                )
                .order_by(ServerOncallShift.starts_at)
            )
        ).all()
    )
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }
    lines = [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Discord GPUI//Oncall//CN",
        "CALSCALE:GREGORIAN",
        f"X-WR-CALNAME:{_escape(server.name)} 值班表",
    ]
    for row in rows:
        user = users.get(row.user_id)
        name = user.display_name if user else "已注销用户"
        summary = f"值班：{name}"
        description = row.note or f"{server.name} 值班轮班"
        lines.extend(
            [
                "BEGIN:VEVENT",
                f"UID:{row.id}@discord-gpui",
                f"DTSTAMP:{_ics_time(now)}",
                f"DTSTART:{_ics_time(row.starts_at)}",
                f"DTEND:{_ics_time(row.ends_at)}",
                f"SUMMARY:{_escape(summary)}",
                f"DESCRIPTION:{_escape(description)}",
                "END:VEVENT",
            ]
        )
    lines.append("END:VCALENDAR")
    body = "\r\n".join(lines) + "\r\n"
    return Response(
        content=body,
        media_type="text/calendar; charset=utf-8",
        headers={"Cache-Control": "no-store"},
    )

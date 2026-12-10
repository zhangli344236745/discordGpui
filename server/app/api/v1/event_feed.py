"""服务器活动只读 iCal 订阅：/event-feeds/{token}.ics。"""

from datetime import UTC, datetime, timedelta

from fastapi import APIRouter, Depends, Response
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.models import Channel, Server, ServerEvent

router = APIRouter(tags=["events"])

FEED_DAYS = 180


def _ics_time(value: datetime) -> str:
    if value.tzinfo is None:
        value = value.replace(tzinfo=UTC)
    return value.astimezone(UTC).strftime("%Y%m%dT%H%M%SZ")


def _escape(value: str) -> str:
    return (
        value.replace("\\", "\\\\")
        .replace(";", "\\;")
        .replace(",", "\\,")
        .replace("\n", "\\n")
    )


@router.get("/event-feeds/{token}.ics")
async def event_feed(token: str, db: AsyncSession = Depends(get_db)) -> Response:
    import hashlib

    digest = hashlib.sha256(token.encode()).hexdigest()
    server = await db.scalar(
        select(Server).where(Server.event_feed_token_hash == digest)
    )
    if server is None:
        return Response(status_code=404)
    now = utcnow()
    until = now + timedelta(days=FEED_DAYS)
    rows = list(
        (
            await db.scalars(
                select(ServerEvent)
                .where(
                    ServerEvent.server_id == server.id,
                    ServerEvent.starts_at >= now - timedelta(days=1),
                    ServerEvent.starts_at < until,
                )
                .order_by(ServerEvent.starts_at)
            )
        ).all()
    )
    channels = {
        channel.id: channel.name
        for channel in (
            await db.scalars(
                select(Channel).where(
                    Channel.id.in_([row.channel_id for row in rows if row.channel_id] or [""])
                )
            )
        ).all()
    }
    lines = [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Discord GPUI//Events//CN",
        "CALSCALE:GREGORIAN",
        f"X-WR-CALNAME:{_escape(server.name)} 活动",
    ]
    for row in rows:
        start = row.starts_at
        if start.tzinfo is None:
            start = start.replace(tzinfo=now.tzinfo)
        end = start + timedelta(minutes=row.duration_minutes)
        location = channels.get(row.channel_id or "", "")
        lines.extend(
            [
                "BEGIN:VEVENT",
                f"UID:{row.id}@discord-gpui",
                f"DTSTAMP:{_ics_time(now)}",
                f"DTSTART:{_ics_time(start)}",
                f"DTEND:{_ics_time(end)}",
                f"SUMMARY:{_escape(row.title)}",
                f"DESCRIPTION:{_escape(row.description or row.category)}",
                f"LOCATION:{_escape(location)}",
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

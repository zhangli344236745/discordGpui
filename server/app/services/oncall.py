"""值班解析：当前轮班优先，没有时回落到服务器兜底值班人。"""

from datetime import UTC, datetime

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import utcnow
from app.models import Server, ServerOncallShift


def as_utc(value: datetime) -> datetime:
    return value.replace(tzinfo=UTC) if value.tzinfo is None else value


def parse_time(value: str) -> datetime:
    parsed = datetime.fromisoformat(value.strip().replace("Z", "+00:00"))
    return parsed if parsed.tzinfo else parsed.replace(tzinfo=UTC)


async def current_shift(
    db: AsyncSession, server_id: str, now: datetime | None = None
) -> ServerOncallShift | None:
    now = now or utcnow()
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift)
                .where(
                    ServerOncallShift.server_id == server_id,
                    ServerOncallShift.starts_at <= now,
                    ServerOncallShift.ends_at > now,
                )
                .order_by(ServerOncallShift.starts_at.desc())
                .limit(1)
            )
        ).all()
    )
    return rows[0] if rows else None


async def resolve(
    db: AsyncSession, server: Server, now: datetime | None = None
) -> tuple[str | None, str, str]:
    """返回 (user_id, note, source)。source 为 shift / fallback / none。"""
    shift = await current_shift(db, server.id, now)
    if shift is not None:
        return shift.user_id, shift.note, "shift"
    if server.oncall_user_id:
        return server.oncall_user_id, server.oncall_note, "fallback"
    return None, "", "none"

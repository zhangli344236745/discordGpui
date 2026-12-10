"""新成员加入通知：写入服务器所有者通知中心。"""

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.models import Channel, Server, User
from app.services import notifications


async def notify_owner(
    db: AsyncSession,
    server: Server,
    user: User,
    source: str,
) -> None:
    if not server.join_notify or server.owner_id == user.id:
        return
    channel_id = await db.scalar(
        select(Channel.id)
        .where(Channel.server_id == server.id)
        .order_by(Channel.position)
        .limit(1)
    )
    if channel_id is None:
        return
    notifications.create(
        db,
        server.owner_id,
        "system",
        "channel",
        channel_id,
        title=f"新成员加入：{user.display_name}",
        body=f"{user.display_name} {source}。",
    )

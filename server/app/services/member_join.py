"""新成员加入通知：写入服务器所有者通知中心。"""

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import utcnow
from app.ids import new_id
from app.models import Channel, MemberRole, Message, Role, Server, User
from app.realtime import outbox
from app.realtime.events import Event
from app.services import notifications

SYSTEM_EMAIL = "system@discord-gpui.local"


async def _system_user(db: AsyncSession) -> User:
    user = await db.scalar(select(User).where(User.email == SYSTEM_EMAIL))
    if user is not None:
        return user
    user = User(
        id=new_id(),
        username="system",
        tag="0000",
        email=SYSTEM_EMAIL,
        password_hash="!",
        display_name="系统",
        avatar_color=0x5865F2,
        email_verified=True,
        is_bot=True,
    )
    db.add(user)
    await db.flush()
    return user


async def apply_join_roles(db: AsyncSession, server: Server, user: User) -> None:
    """按服务器配置为新成员分配自动角色。"""
    for role_id in server.join_role_ids or []:
        role = await db.get(Role, role_id)
        if role is None or role.server_id != server.id or role.is_everyone:
            continue
        if await db.get(MemberRole, (server.id, user.id, role.id)) is None:
            db.add(MemberRole(server_id=server.id, user_id=user.id, role_id=role.id))


async def send_welcome(db: AsyncSession, server: Server, user: User) -> None:
    """向配置的欢迎频道写入一条系统消息。"""
    if not server.welcome_channel_id:
        return
    channel = await db.get(Channel, server.welcome_channel_id)
    if channel is None or channel.server_id != server.id or channel.kind != "text":
        return
    system = await _system_user(db)
    template = server.welcome_message_template.strip()
    content = (
        template.replace("{user}", user.display_name).replace(
            "{server}", server.name
        )
        if template
        else f"欢迎 {user.display_name} 加入 {server.name}！"
    )
    message = Message(
        id=new_id(),
        channel_id=channel.id,
        author_id=system.id,
        content=content[:4000],
        msg_type="text",
        created_at=utcnow(),
    )
    db.add(message)
    await db.flush()
    from app.api.v1.messages import serialize

    data = (await serialize(db, [message], system.id))[0].model_dump()
    data["server_id"] = server.id
    outbox.queue(db, "server", server.id, Event.MESSAGE_CREATE, data)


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

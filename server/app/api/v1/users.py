from datetime import UTC, timedelta

from fastapi import APIRouter, Depends, status
from sqlalchemy import func, or_, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import current_user, is_platform_admin
from app.errors import bad_request, conflict, not_found
from app.ids import new_tag
from app.models import (
    Channel,
    ChannelFavorite,
    DiscoverFavorite,
    DmChannel,
    Friendship,
    Server,
    ServerFolder,
    ServerMember,
    User,
    UserSettings,
)
from app.realtime import outbox
from app.realtime.bus import bus
from app.realtime.events import Event
from app.schemas.user import (
    ChannelFavoriteOrderIn,
    ServerFolderIn,
    ServerFolderOrderIn,
    ServerFolderPatch,
    SettingsOut,
    SettingsPatch,
    StatusIn,
    TranslationTargetIn,
    UserOut,
    UserPatch,
)

router = APIRouter(prefix="/users", tags=["users"])


def _out(user: User, include_email: bool = False) -> UserOut:
    data = UserOut.model_validate(user)
    data.email = user.email if include_email else None
    data.platform_admin = is_platform_admin(user)
    expires = user.custom_status_expires_at
    if expires is not None:
        aware = expires if expires.tzinfo is not None else expires.replace(tzinfo=UTC)
        if aware <= utcnow():
            data.custom_status = ""
            data.custom_status_expires_at = None
    return data


async def _settings(db: AsyncSession, user_id: str) -> UserSettings:
    row = await db.get(UserSettings, user_id)
    if row is None:  # 老账号兜底，避免 404
        row = UserSettings(user_id=user_id)
        db.add(row)
        await db.commit()
    return row


@router.get("/@me", response_model=UserOut)
async def me(user: User = Depends(current_user)) -> UserOut:
    return _out(user, include_email=True)


@router.patch("/@me", response_model=UserOut)
async def patch_me(body: UserPatch, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)) -> UserOut:
    if body.username is not None and body.username != user.username:
        # 改名同时换 tag，避免与他人撞名
        user.username = body.username
        user.tag = new_tag()
    if body.display_name is not None:
        if not body.display_name.strip():
            raise bad_request("显示名称不能为空", "display_name")
        user.display_name = body.display_name.strip()
    if body.email is not None and body.email != user.email:
        exists = await db.scalar(select(User.id).where(User.email == body.email.lower()))
        if exists is not None:
            raise conflict("邮箱已被使用", "email")
        user.email = body.email.lower()
        user.email_verified = False
    if body.about is not None:
        user.about = body.about
    if body.custom_status is not None:
        user.custom_status = body.custom_status.strip()
        if not user.custom_status:
            user.custom_status_expires_at = None
        elif body.custom_status_duration_minutes is not None:
            user.custom_status_expires_at = (
                None
                if body.custom_status_duration_minutes == 0
                else utcnow() + timedelta(minutes=body.custom_status_duration_minutes)
            )
    elif body.custom_status_duration_minutes is not None and user.custom_status:
        user.custom_status_expires_at = (
            None
            if body.custom_status_duration_minutes == 0
            else utcnow() + timedelta(minutes=body.custom_status_duration_minutes)
        )
    if body.avatar_color is not None:
        user.avatar_color = body.avatar_color

    await db.commit()
    friend_ids = list(
        (await db.scalars(select(Friendship.friend_id).where(Friendship.user_id == user.id))).all()
    )
    for fid in friend_ids:
        await bus.to_user(
            fid,
            Event.PRESENCE_UPDATE,
            {
                "user_id": user.id,
                "status": user.status,
                "custom_status": user.custom_status,
            },
        )
    return _out(user, include_email=True)


@router.patch("/@me/status", response_model=UserOut)
async def patch_status(
    body: StatusIn, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> UserOut:
    user.status = body.status
    await db.commit()

    # 只推给好友，别人不需要知道
    friend_ids = list((await db.scalars(select(Friendship.friend_id).where(Friendship.user_id == user.id))).all())
    for fid in friend_ids:
        await bus.to_user(
            fid,
            Event.PRESENCE_UPDATE,
            {
                "user_id": user.id,
                "status": body.status,
                "custom_status": user.custom_status,
            },
        )
    return _out(user, include_email=True)


@router.get("/@me/discover-favorites")
async def list_discover_favorites(
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[str]:
    return list(
        (
            await db.scalars(
                select(DiscoverFavorite.server_id)
                .where(DiscoverFavorite.user_id == user.id)
                .order_by(DiscoverFavorite.created_at.desc())
            )
        ).all()
    )


@router.put("/@me/discover-favorites/{server_id}", status_code=status.HTTP_204_NO_CONTENT)
async def add_discover_favorite(
    server_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    if await db.get(Server, server_id) is None:
        raise not_found("服务器")
    if await db.get(DiscoverFavorite, (user.id, server_id)) is None:
        db.add(DiscoverFavorite(user_id=user.id, server_id=server_id))
        await db.commit()


@router.delete("/@me/discover-favorites/{server_id}", status_code=status.HTTP_204_NO_CONTENT)
async def remove_discover_favorite(
    server_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    row = await db.get(DiscoverFavorite, (user.id, server_id))
    if row is not None:
        await db.delete(row)
        await db.commit()


@router.get("/@me/channel-favorites")
async def list_channel_favorites(
    db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> list[str]:
    rows = (
        await db.scalars(
            select(ChannelFavorite)
            .where(ChannelFavorite.user_id == user.id)
            .order_by(ChannelFavorite.position, ChannelFavorite.created_at)
        )
    ).all()
    return [row.channel_id for row in rows]


async def _favorite_channel(db: AsyncSession, user_id: str, channel_id: str) -> Channel:
    channel = await db.get(Channel, channel_id)
    if channel is None or channel.server_id is None:
        raise not_found("频道")
    member = await db.scalar(
        select(ServerMember).where(
            ServerMember.server_id == channel.server_id,
            ServerMember.user_id == user_id,
        )
    )
    if member is None:
        raise not_found("频道")
    return channel


@router.put("/@me/channel-favorites/order", status_code=status.HTTP_204_NO_CONTENT)
async def reorder_channel_favorites(
    body: ChannelFavoriteOrderIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    rows = (
        await db.scalars(
            select(ChannelFavorite).where(ChannelFavorite.user_id == user.id)
        )
    ).all()
    by_id = {row.channel_id: row for row in rows}
    order: list[str] = []
    for channel_id in body.order:
        if channel_id in order:
            raise bad_request("收藏顺序包含重复的频道 ID", "order")
        if channel_id not in by_id:
            raise bad_request("只能排序已收藏的频道", "order")
        order.append(channel_id)
    for position, channel_id in enumerate(order):
        by_id[channel_id].position = position
    outbox.queue(db, "user", user.id, Event.CHANNEL_FAVORITES_UPDATE, {})
    await db.commit()


@router.put("/@me/channel-favorites/{channel_id}", status_code=status.HTTP_204_NO_CONTENT)
async def add_channel_favorite(
    channel_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    await _favorite_channel(db, user.id, channel_id)
    row = await db.get(ChannelFavorite, (user.id, channel_id))
    if row is None:
        last = await db.scalar(
            select(func.max(ChannelFavorite.position)).where(
                ChannelFavorite.user_id == user.id
            )
        )
        db.add(
            ChannelFavorite(
                user_id=user.id,
                channel_id=channel_id,
                position=(last + 1) if last is not None else 0,
            )
        )
        outbox.queue(db, "user", user.id, Event.CHANNEL_FAVORITES_UPDATE, {})
        await db.commit()


@router.delete("/@me/channel-favorites/{channel_id}", status_code=status.HTTP_204_NO_CONTENT)
async def remove_channel_favorite(
    channel_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    row = await db.get(ChannelFavorite, (user.id, channel_id))
    if row is not None:
        await db.delete(row)
        outbox.queue(db, "user", user.id, Event.CHANNEL_FAVORITES_UPDATE, {})
        await db.commit()


@router.get("/@me/translation-target")
async def get_translation_target(
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    settings_row = await _settings(db, user.id)
    return {
        "target": settings_row.translation_target,
        "hide_original": settings_row.translation_hide_original,
    }


@router.patch("/@me/translation-target")
async def set_translation_target(
    body: TranslationTargetIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    allowed = {"", "auto", "zh", "en", "ja", "ko", "fr", "de", "es", "ru"}
    settings_row = await _settings(db, user.id)
    if body.target is not None:
        target = body.target.strip()
        if target not in allowed:
            raise bad_request("不支持的翻译目标语言", "target")
        settings_row.translation_target = target
    if body.hide_original is not None:
        settings_row.translation_hide_original = body.hide_original
    await db.commit()
    return {
        "target": settings_row.translation_target,
        "hide_original": settings_row.translation_hide_original,
    }


MAX_SERVER_FOLDERS = 10


def _folder_out(row: ServerFolder) -> dict:
    return {
        "id": row.id,
        "name": row.name,
        "color": row.color,
        "collapsed": row.collapsed,
        "position": row.position,
        "server_ids": list(row.server_ids or []),
    }


def _queue_folder_update(db: AsyncSession, user_id: str) -> None:
    """多端同步：文件夹任意变更后通知该用户其它在线设备重新拉取。"""
    outbox.queue(db, "user", user_id, Event.SERVER_FOLDERS_UPDATE, {})


async def _folder_for_user(db: AsyncSession, user_id: str, folder_id: str) -> ServerFolder:
    row = await db.get(ServerFolder, folder_id)
    if row is None or row.user_id != user_id:
        raise not_found("服务器文件夹")
    return row


async def _folder_name_taken(
    db: AsyncSession, user_id: str, name: str, folder_id: str | None = None
) -> bool:
    query = select(ServerFolder.id).where(
        ServerFolder.user_id == user_id, ServerFolder.name == name
    )
    if folder_id is not None:
        query = query.where(ServerFolder.id != folder_id)
    return await db.scalar(query) is not None


@router.get("/@me/server-folders")
async def list_server_folders(
    db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> dict:
    rows = (
        await db.scalars(
            select(ServerFolder)
            .where(ServerFolder.user_id == user.id)
            .order_by(ServerFolder.position, ServerFolder.created_at)
        )
    ).all()
    return {"folders": [_folder_out(row) for row in rows]}


@router.post("/@me/server-folders", status_code=status.HTTP_201_CREATED)
async def create_server_folder(
    body: ServerFolderIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    name = body.name.strip()
    if not name:
        raise bad_request("文件夹名称不能为空", "name")
    if await _folder_name_taken(db, user.id, name):
        raise conflict("文件夹名称已存在", "name")
    count = await db.scalar(
        select(func.count()).select_from(ServerFolder).where(ServerFolder.user_id == user.id)
    )
    if (count or 0) >= MAX_SERVER_FOLDERS:
        raise bad_request(f"最多创建 {MAX_SERVER_FOLDERS} 个文件夹", "name")
    last = await db.scalar(
        select(func.max(ServerFolder.position)).where(ServerFolder.user_id == user.id)
    )
    row = ServerFolder(
        user_id=user.id,
        name=name,
        color=body.color if body.color is not None else 0x5865F2,
        position=(last + 1) if last is not None else 0,
        server_ids=[],
    )
    db.add(row)
    _queue_folder_update(db, user.id)
    await db.commit()
    await db.refresh(row)
    return _folder_out(row)


@router.put("/@me/server-folders/order")
async def reorder_server_folders(
    body: ServerFolderOrderIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    rows = (
        await db.scalars(select(ServerFolder).where(ServerFolder.user_id == user.id))
    ).all()
    by_id = {row.id: row for row in rows}
    order: list[str] = []
    for folder_id in body.order:
        if folder_id not in by_id or folder_id in order:
            raise bad_request("文件夹顺序包含无效或重复的 ID", "order")
        order.append(folder_id)
    if len(order) != len(rows):
        raise bad_request("文件夹顺序必须包含全部文件夹", "order")
    for position, folder_id in enumerate(order):
        by_id[folder_id].position = position
    _queue_folder_update(db, user.id)
    await db.commit()
    ordered = sorted(rows, key=lambda row: row.position)
    return {"folders": [_folder_out(row) for row in ordered]}


@router.patch("/@me/server-folders/{folder_id}")
async def patch_server_folder(
    folder_id: str,
    body: ServerFolderPatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    row = await _folder_for_user(db, user.id, folder_id)
    if body.name is not None:
        name = body.name.strip()
        if not name:
            raise bad_request("文件夹名称不能为空", "name")
        if await _folder_name_taken(db, user.id, name, row.id):
            raise conflict("文件夹名称已存在", "name")
        row.name = name
    if body.color is not None:
        row.color = body.color
    if body.collapsed is not None:
        row.collapsed = body.collapsed
    if body.server_ids is not None:
        server_ids: list[str] = []
        for server_id in body.server_ids:
            if server_id and server_id not in server_ids:
                server_ids.append(server_id)
        if server_ids:
            joined = set(
                (
                    await db.scalars(
                        select(ServerMember.server_id).where(
                            ServerMember.user_id == user.id,
                            ServerMember.server_id.in_(server_ids),
                        )
                    )
                ).all()
            )
            if any(server_id not in joined for server_id in server_ids):
                raise bad_request("服务器不存在或尚未加入", "server_ids")
        # 一个服务器只属于一个文件夹：从其它文件夹里移除。
        others = (
            await db.scalars(
                select(ServerFolder).where(
                    ServerFolder.user_id == user.id, ServerFolder.id != row.id
                )
            )
        ).all()
        for other in others:
            current = list(other.server_ids or [])
            kept = [server_id for server_id in current if server_id not in server_ids]
            if kept != current:
                other.server_ids = kept
        row.server_ids = server_ids
    _queue_folder_update(db, user.id)
    await db.commit()
    await db.refresh(row)
    return _folder_out(row)


@router.delete("/@me/server-folders/{folder_id}", status_code=status.HTTP_204_NO_CONTENT)
async def delete_server_folder(
    folder_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    row = await _folder_for_user(db, user.id, folder_id)
    await db.delete(row)
    _queue_folder_update(db, user.id)
    await db.commit()


@router.get("/@me/settings", response_model=SettingsOut)
async def get_settings(db: AsyncSession = Depends(get_db), user: User = Depends(current_user)) -> SettingsOut:
    return SettingsOut.model_validate(await _settings(db, user.id))


@router.patch("/@me/settings", response_model=SettingsOut)
async def patch_settings(
    body: SettingsPatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> SettingsOut:
    row = await _settings(db, user.id)
    for field, value in body.model_dump(exclude_none=True).items():
        setattr(row, field, value)
    await db.commit()
    return SettingsOut.model_validate(row)


@router.get("/@me/shortcuts")
async def shortcuts(user: User = Depends(current_user)) -> dict:
    """Demo：快捷键映射存在客户端，这里只回默认值，接后端后可覆盖。"""
    return {
        "quick_switcher": "Mod+K",
        "close_overlay": "Escape",
        "send_message": "Enter",
        "newline": "Shift+Enter",
    }


@router.get("/{user_id}", response_model=UserOut)
async def get_user(user_id: str, db: AsyncSession = Depends(get_db)) -> UserOut:
    target = await db.get(User, user_id)
    if target is None:
        raise not_found("用户")
    return _out(target)


@router.get("/{user_id}/mutual")
async def mutual(user_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)) -> dict:
    my_servers = set((await db.scalars(select(ServerMember.server_id).where(ServerMember.user_id == user.id))).all())
    their_servers = set((await db.scalars(select(ServerMember.server_id).where(ServerMember.user_id == user_id))).all())
    my_friends = set((await db.scalars(select(Friendship.friend_id).where(Friendship.user_id == user.id))).all())
    their_friends = set((await db.scalars(select(Friendship.friend_id).where(Friendship.user_id == user_id))).all())
    # 共同会话也算一种关系
    common_dms = list(
        (
            await db.scalars(
                select(DmChannel.id).where(
                    or_(
                        (DmChannel.user_a == user.id) & (DmChannel.user_b == user_id),
                        (DmChannel.user_a == user_id) & (DmChannel.user_b == user.id),
                    )
                )
            )
        ).all()
    )
    return {
        "servers": sorted(my_servers & their_servers),
        "friends": sorted(my_friends & their_friends),
        "dms": common_dms,
    }

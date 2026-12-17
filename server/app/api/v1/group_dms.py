"""多人私信：创建、列表、文本消息、已读与正在输入（v1）。"""

from __future__ import annotations

from datetime import datetime

from fastapi import APIRouter, Depends, Query, status
from pydantic import BaseModel, Field
from sqlalchemy import and_, func, or_, select
from sqlalchemy.exc import IntegrityError
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db, utcnow
from app.deps import current_user
from app.errors import ApiError, ErrorCode, not_found
from app.ids import new_id
from app.livekit import token as livekit_token
from app.models import (
    Attachment,
    GroupCall,
    GroupCallInvite,
    GroupCallParticipant,
    GroupDm,
    GroupDmMember,
    GroupDmMessage,
    GroupDmMessageEdit,
    GroupDmReaction,
    GroupRole,
    User,
)
from app.realtime import outbox
from app.realtime.bus import bus
from app.realtime.events import Event
from app.services import notifications, ratelimit
from app.services.storage import storage

router = APIRouter(tags=["group-dms"])

MAX_MEMBERS = 10


class GroupDmCreate(BaseModel):
    name: str = Field(default="", max_length=100)
    member_ids: list[str] = Field(min_length=1, max_length=MAX_MEMBERS - 1)


class GroupMessageCreate(BaseModel):
    content: str = Field(default="", max_length=4000)
    reply_to: str | None = None
    client_nonce: str | None = Field(default=None, max_length=64)
    attachment_ids: list[str] = Field(default_factory=list)
    voice_duration_ms: int | None = Field(default=None, ge=0, le=600000)
    voice_waveform: list[int] = Field(default_factory=list, max_length=64)


class GroupUpdate(BaseModel):
    name: str = Field(min_length=1, max_length=100)


class GroupAnnouncementUpdate(BaseModel):
    text: str = Field(default="", max_length=1000)


class GroupRoleCreate(BaseModel):
    name: str = Field(min_length=1, max_length=20)
    color: int = Field(default=0x99AAB5, ge=0, le=0xFFFFFF)
    can_manage_members: bool = False
    can_edit_info: bool = False


class GroupRoleUpdate(BaseModel):
    name: str | None = Field(default=None, min_length=1, max_length=20)
    color: int | None = Field(default=None, ge=0, le=0xFFFFFF)
    can_manage_members: bool | None = None
    can_edit_info: bool | None = None


class GroupMemberCustomRole(BaseModel):
    role_id: str | None = None


class GroupPermissionsUpdate(BaseModel):
    admin_can_manage_members: bool | None = None
    admin_can_edit_info: bool | None = None
    members_can_add: bool | None = None


class GroupMemberRoleIn(BaseModel):
    role: str = Field(pattern="^(admin|member)$")


class GroupMembersIn(BaseModel):
    user_ids: list[str] = Field(min_length=1, max_length=MAX_MEMBERS)


class GroupMessageUpdate(BaseModel):
    content: str = Field(min_length=1, max_length=4000)


class GroupReactionIn(BaseModel):
    emoji: str = Field(min_length=1, max_length=32)


class GroupCallIn(BaseModel):
    kind: str = Field(default="voice", pattern="^(voice|video)$")


class GroupCallParticipantIn(BaseModel):
    muted: bool


class GroupCallDeclineIn(BaseModel):
    reason: str = Field(default="declined", pattern="^(declined|timeout)$")


class GroupCallStateIn(BaseModel):
    mic: bool = True
    camera: bool = False
    screen: bool = False
    deaf: bool = False


class GroupReadIn(BaseModel):
    last_read_message_id: str | None = None


def _iso(value: datetime | None) -> str | None:
    return value.isoformat().replace("+00:00", "Z") if value else None


async def _require_group(db: AsyncSession, group_id: str, user_id: str) -> GroupDm:
    group = await db.get(GroupDm, group_id)
    if group is None:
        raise not_found("群组私信")
    member = await db.get(GroupDmMember, (group.id, user_id))
    if member is None:
        raise not_found("群组私信")
    return group


async def _members(db: AsyncSession, group_id: str) -> list[User]:
    return list(
        (
            await db.scalars(
                select(User)
                .join(GroupDmMember, GroupDmMember.user_id == User.id)
                .where(GroupDmMember.group_id == group_id)
                .order_by(GroupDmMember.joined_at)
            )
        ).all()
    )


async def _can_edit_info(
    db: AsyncSession, group: GroupDm, member: GroupDmMember | None, user_id: str
) -> bool:
    if group.owner_id == user_id:
        return True
    if member is None:
        return False
    if member.role == "admin" and group.admin_can_edit_info:
        return True
    if member.group_role_id:
        role = await db.get(GroupRole, member.group_role_id)
        return bool(role and role.can_edit_info)
    return False


async def _can_manage_members(
    db: AsyncSession, group: GroupDm, member: GroupDmMember | None, user_id: str
) -> bool:
    if group.owner_id == user_id:
        return True
    if member is None:
        return False
    if member.role == "admin" and group.admin_can_manage_members:
        return True
    if member.group_role_id:
        role = await db.get(GroupRole, member.group_role_id)
        return bool(role and role.can_manage_members)
    return False


async def _summaries(
    db: AsyncSession, groups: list[GroupDm], viewer_id: str
) -> list[dict]:
    if not groups:
        return []
    groups = list(groups)
    group_ids = [group.id for group in groups]

    member_rows = (
        await db.execute(
            select(GroupDmMember, User)
            .join(User, User.id == GroupDmMember.user_id)
            .where(GroupDmMember.group_id.in_(group_ids))
            .order_by(GroupDmMember.joined_at)
        )
    ).all()
    members_by_group: dict[str, list[User]] = {}
    custom_role_by_member: dict[tuple[str, str], str | None] = {}
    roles_by_group: dict[str, dict[str, str]] = {}
    for member, user in member_rows:
        members_by_group.setdefault(member.group_id, []).append(user)
        roles_by_group.setdefault(member.group_id, {})[user.id] = member.role
        custom_role_by_member[(member.group_id, user.id)] = member.group_role_id

    role_rows = (
        await db.scalars(
            select(GroupRole)
            .where(GroupRole.group_id.in_(group_ids))
            .order_by(GroupRole.position, GroupRole.id)
        )
    ).all()
    custom_roles_by_group: dict[str, list[GroupRole]] = {}
    for role in role_rows:
        custom_roles_by_group.setdefault(role.group_id, []).append(role)

    unread_rows = (
        await db.execute(
            select(GroupDmMessage.group_id, func.count())
            .join(
                GroupDmMember,
                and_(
                    GroupDmMember.group_id == GroupDmMessage.group_id,
                    GroupDmMember.user_id == viewer_id,
                ),
            )
            .where(
                GroupDmMessage.group_id.in_(group_ids),
                GroupDmMessage.deleted_at.is_(None),
                GroupDmMessage.author_id != viewer_id,
                or_(
                    GroupDmMember.last_read_message_id.is_(None),
                    GroupDmMessage.id > GroupDmMember.last_read_message_id,
                ),
            )
            .group_by(GroupDmMessage.group_id)
        )
    ).all()
    unread_by_group = {group_id: int(count) for group_id, count in unread_rows}

    last_ids = (
        select(func.max(GroupDmMessage.id))
        .where(
            GroupDmMessage.group_id.in_(group_ids),
            GroupDmMessage.deleted_at.is_(None),
        )
        .group_by(GroupDmMessage.group_id)
        .scalar_subquery()
    )
    last_rows = (
        await db.scalars(select(GroupDmMessage).where(GroupDmMessage.id.in_(last_ids)))
    ).all()
    last_by_group = {message.group_id: message for message in last_rows}

    result = []
    for group in groups:
        members = members_by_group.get(group.id, [])
        roles = roles_by_group.get(group.id, {})
        last = last_by_group.get(group.id)
        names = [member.display_name for member in members if member.id != viewer_id] or [
            member.display_name for member in members
        ]
        name = group.name.strip() or (
            ("、".join(names) + " 的群聊") if names else "群组私信"
        )
        result.append(
            {
                "id": group.id,
                "name": name,
                "owner_id": group.owner_id,
                "members": [
                    {
                        "id": member.id,
                        "name": member.display_name,
                        "color": member.avatar_color,
                        "role": "owner" if member.id == group.owner_id else roles.get(member.id, "member"),
                        "custom_role_id": custom_role_by_member.get((group.id, member.id)),
                    }
                    for member in members
                ],
                "unread": unread_by_group.get(group.id, 0),
                "last_message": (
                    (last.content or ("[贴纸]" if last.msg_type != "text" else ""))
                    if last
                    else ""
                ),
                "last_at": _iso(last.created_at) if last else None,
                "roles": [
                    {
                        "id": role.id,
                        "name": role.name,
                        "color": role.color,
                        "can_manage_members": role.can_manage_members,
                        "can_edit_info": role.can_edit_info,
                    }
                    for role in custom_roles_by_group.get(group.id, [])
                ],
                "announcement": group.announcement,
                "announcement_by": group.announcement_by,
                "announcement_updated_at": _iso(group.announcement_updated_at),
                "admin_can_manage_members": group.admin_can_manage_members,
                "admin_can_edit_info": group.admin_can_edit_info,
                "members_can_add": group.members_can_add,
            }
        )
    return result


async def _summary(db: AsyncSession, group: GroupDm, viewer_id: str) -> dict:
    return (await _summaries(db, [group], viewer_id))[0]


async def _messages_out(
    db: AsyncSession, messages: list[GroupDmMessage], viewer_id: str | None = None
) -> list[dict]:
    if not messages:
        return []
    message_ids = [message.id for message in messages]
    author_ids = {message.author_id for message in messages}
    authors = {
        user.id: user
        for user in (
            await db.scalars(select(User).where(User.id.in_(author_ids)))
        ).all()
    }
    attachment_rows = (
        await db.scalars(
            select(Attachment).where(Attachment.message_id.in_(message_ids))
        )
    ).all()
    attachments: dict[str, list[dict]] = {}
    for item in attachment_rows:
        data = {
            "id": item.id,
            "filename": item.filename,
            "mime": item.mime,
            "size": item.size,
            "url": storage.url_for(item.storage_key),
        }
        if item.thumb_storage_key:
            data["thumbnail_url"] = storage.url_for(item.thumb_storage_key)
        attachments.setdefault(item.message_id or "", []).append(data)

    reaction_rows = (
        await db.scalars(
            select(GroupDmReaction).where(
                GroupDmReaction.group_message_id.in_(message_ids)
            )
        )
    ).all()
    reactions_by_message: dict[str, list[GroupDmReaction]] = {}
    for row in reaction_rows:
        reactions_by_message.setdefault(row.group_message_id, []).append(row)

    result = []
    for message in messages:
        author = authors.get(message.author_id)
        reactions: dict[str, dict] = {}
        for row in reactions_by_message.get(message.id, []):
            item = reactions.setdefault(
                row.emoji, {"emoji": row.emoji, "count": 0, "me": False}
            )
            item["count"] += 1
            if viewer_id is not None and row.user_id == viewer_id:
                item["me"] = True
        result.append(
            {
                "id": message.id,
                "group_id": message.group_id,
                "author": {
                    "id": message.author_id,
                    "name": author.display_name if author else "已注销用户",
                    "color": author.avatar_color if author else 0x808080,
                },
                "content": message.content,
                "type": message.msg_type,
                "payload": message.payload,
                "reply_to": message.reply_to,
                "client_nonce": message.client_nonce,
                "edited_at": _iso(message.edited_at),
                "created_at": _iso(message.created_at),
                "attachments": attachments.get(message.id, []),
                "reactions": list(reactions.values()),
            }
        )
    return result


async def _message_out(
    db: AsyncSession, message: GroupDmMessage, viewer_id: str | None = None
) -> dict:
    return (await _messages_out(db, [message], viewer_id))[0]


async def _active_call(db: AsyncSession, group_id: str) -> GroupCall | None:
    return await db.scalar(
        select(GroupCall)
        .where(GroupCall.group_id == group_id, GroupCall.state == "active")
        .order_by(GroupCall.id.desc())
        .limit(1)
    )


async def _call_payload(db: AsyncSession, call: GroupCall) -> dict:
    rows = (
        await db.scalars(
            select(GroupCallParticipant).where(
                GroupCallParticipant.call_id == call.id,
                GroupCallParticipant.left_at.is_(None),
            )
        )
    ).all()
    invite_rows = (
        await db.scalars(
            select(GroupCallInvite)
            .where(GroupCallInvite.call_id == call.id)
            .order_by(GroupCallInvite.created_at)
        )
    ).all()
    user_ids = [row.user_id for row in rows] + [row.user_id for row in invite_rows]
    users = {
        user.id: user
        for user in (
            await db.scalars(select(User).where(User.id.in_(user_ids or [""])))
        ).all()
    }
    return {
        "id": call.id,
        "group_id": call.group_id,
        "kind": call.kind,
        "state": call.state,
        "started_by": call.started_by,
        "participants": [
            {
                "id": row.user_id,
                "name": users[row.user_id].display_name
                if row.user_id in users
                else "已注销用户",
                "color": users[row.user_id].avatar_color
                if row.user_id in users
                else 0x808080,
                "muted": bool(row.muted),
                "mic_on": bool(row.mic_on),
                "camera_on": bool(row.camera_on),
                "screen_on": bool(row.screen_on),
                "deaf": bool(row.deaf),
            }
            for row in rows
        ],
        "invites": [
            {
                "id": row.user_id,
                "name": users[row.user_id].display_name
                if row.user_id in users
                else "已注销用户",
                "color": users[row.user_id].avatar_color
                if row.user_id in users
                else 0x808080,
                "state": row.state,
            }
            for row in invite_rows
        ],
        "created_at": _iso(call.created_at),
    }


async def _broadcast_call(
    db: AsyncSession, group: GroupDm, call: GroupCall, event: str
) -> None:
    payload = await _call_payload(db, call)
    for member in await _members(db, group.id):
        await bus.to_user(member.id, event, payload)


async def _join_call(
    db: AsyncSession, group: GroupDm, call: GroupCall, user: User
) -> dict:
    participant = await db.get(GroupCallParticipant, (call.id, user.id))
    if participant is None:
        db.add(GroupCallParticipant(call_id=call.id, user_id=user.id))
    else:
        participant.left_at = None
    invite = await db.get(GroupCallInvite, (call.id, user.id))
    if invite is not None:
        invite.state = "accepted"
        invite.responded_at = utcnow()
    await db.commit()
    return {
        "call": await _call_payload(db, call),
        "token": livekit_token.build_token(
            user.id, user.display_name, f"group-call:{call.id}"
        ),
        "url": settings.livekit_url,
    }


@router.post("/group-dms", status_code=status.HTTP_201_CREATED)
async def create_group(
    body: GroupDmCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    ids = []
    for member_id in body.member_ids:
        if member_id != user.id and member_id not in ids:
            ids.append(member_id)
    if not ids:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "至少选择一位成员", "member_ids")
    if len(ids) + 1 > MAX_MEMBERS:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, f"最多 {MAX_MEMBERS} 人", "member_ids")
    users = (await db.scalars(select(User).where(User.id.in_(ids)))).all()
    if len(users) != len(ids):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "存在无效成员", "member_ids")

    fallback = "、".join(member.display_name for member in users) + " 的群聊"
    group = GroupDm(id=new_id(), name=body.name.strip() or fallback, owner_id=user.id)
    db.add(group)
    await db.flush()
    for member_id in [user.id, *ids]:
        db.add(GroupDmMember(group_id=group.id, user_id=member_id))
    await db.flush()

    summary = await _summary(db, group, user.id)
    for member_id in [user.id, *ids]:
        outbox.queue(db, "user", member_id, Event.GROUP_DM_CREATE, summary)
    await db.commit()
    return summary


@router.get("/group-dms")
async def list_groups(
    db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> list[dict]:
    groups = (
        await db.scalars(
            select(GroupDm)
            .join(GroupDmMember, GroupDmMember.group_id == GroupDm.id)
            .where(GroupDmMember.user_id == user.id)
            .order_by(GroupDm.id.desc())
            .limit(100)
        )
    ).all()
    return await _summaries(db, groups, user.id)


@router.get("/group-dms/{group_id}")
async def group_detail(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    return await _summary(db, group, user.id)


@router.get("/group-dms/{group_id}/messages")
async def list_messages(
    group_id: str,
    before: str | None = None,
    after: str | None = None,
    limit: int = Query(default=50, le=100),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    await _require_group(db, group_id, user.id)
    stmt = select(GroupDmMessage).where(
        GroupDmMessage.group_id == group_id, GroupDmMessage.deleted_at.is_(None)
    )
    if before:
        stmt = stmt.where(GroupDmMessage.id < before)
    if after:
        stmt = stmt.where(GroupDmMessage.id > after)
    ordering = GroupDmMessage.id.asc() if after else GroupDmMessage.id.desc()
    rows = list((await db.scalars(stmt.order_by(ordering).limit(limit + 1))).all())
    has_more = len(rows) > limit
    rows = rows[:limit]
    if not after:
        rows.reverse()
    return {
        "items": await _messages_out(db, rows, user.id),
        "has_more": has_more,
    }


@router.get("/group-dms/{group_id}/messages/export")
async def export_group_messages(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    """导出群组私信全部未删除消息；非成员按 404 处理。"""
    group = await _require_group(db, group_id, user.id)
    rows = list(
        (
            await db.scalars(
                select(GroupDmMessage)
                .where(
                    GroupDmMessage.group_id == group.id,
                    GroupDmMessage.deleted_at.is_(None),
                )
                .order_by(GroupDmMessage.id.asc())
            )
        ).all()
    )
    items = await _messages_out(db, rows, user.id)
    return {
        "export_version": 1,
        "kind": "group",
        "exported_at": utcnow().isoformat(),
        "target": {"id": group.id, "name": group.name or "群组私信"},
        "message_count": len(items),
        "messages": items,
    }


@router.post("/group-dms/{group_id}/messages", status_code=status.HTTP_201_CREATED)
async def send_message(
    group_id: str,
    body: GroupMessageCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    ratelimit.check(
        f"msg:{user.id}", settings.rate_limit_messages, settings.rate_limit_window_seconds
    )
    if not body.content.strip() and not body.attachment_ids:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "消息不能为空", "content")
    if body.client_nonce:
        existing = await db.scalar(
            select(GroupDmMessage).where(GroupDmMessage.client_nonce == body.client_nonce)
        )
        if existing is not None:
            return await _message_out(db, existing)

    voice = body.voice_duration_ms is not None
    if voice and len(body.attachment_ids) != 1:
        raise ApiError(
            400,
            ErrorCode.VALIDATION_ERROR,
            "语音消息需要且只能有一个音频附件",
            "voice_duration_ms",
        )
    message = GroupDmMessage(
        id=new_id(),
        group_id=group.id,
        author_id=user.id,
        content=body.content,
        reply_to=body.reply_to,
        client_nonce=body.client_nonce,
        msg_type="voice" if voice else ("attachment" if body.attachment_ids else "text"),
        payload=(
            {
                "duration_ms": body.voice_duration_ms,
                "waveform": [max(0, min(100, value)) for value in body.voice_waveform[:64]],
            }
            if voice
            else None
        ),
    )
    db.add(message)
    if body.attachment_ids:
        for att_id in body.attachment_ids:
            att = await db.get(Attachment, att_id)
            if att is not None and att.owner_id == user.id and att.message_id is None:
                att.message_id = message.id
    member = await db.get(GroupDmMember, (group.id, user.id))
    if member is not None:
        member.last_read_message_id = message.id
    try:
        await db.flush()
    except IntegrityError:
        await db.rollback()
        existing = (
            await db.scalar(
                select(GroupDmMessage).where(
                    GroupDmMessage.client_nonce == body.client_nonce
                )
            )
            if body.client_nonce
            else None
        )
        if existing is None:
            raise
        return await _message_out(db, existing)

    data = await _message_out(db, message)
    members = await _members(db, group.id)
    for member_user in members:
        if member_user.id != user.id:
            notifications.create(
                db,
                member_user.id,
                "dm",
                "group",
                group.id,
                title=group.name or "群组私信",
                body=f"{user.display_name}: {message.content[:160] or '[附件]'}",
                actor_id=user.id,
            )
        outbox.queue(db, "user", member_user.id, Event.GROUP_DM_MESSAGE_CREATE, data)
    await db.commit()
    return data


@router.post("/group-dms/{group_id}/read", status_code=status.HTTP_204_NO_CONTENT)
async def mark_read(
    group_id: str,
    body: GroupReadIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    member = await db.get(GroupDmMember, (group.id, user.id))
    if member is None:
        return
    last = body.last_read_message_id
    if not last:
        last = await db.scalar(
            select(GroupDmMessage.id)
            .where(GroupDmMessage.group_id == group.id)
            .order_by(GroupDmMessage.id.desc())
            .limit(1)
        )
    member.last_read_message_id = last
    await db.commit()


@router.post("/group-dms/{group_id}/typing", status_code=status.HTTP_202_ACCEPTED)
async def typing(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    for member in await _members(db, group.id):
        if member.id == user.id:
            continue
        await bus.to_user(
            member.id,
            Event.TYPING_START,
            {
                "group_id": group.id,
                "user_id": user.id,
                "name": user.display_name,
            },
        )
    return {"ok": True}


async def _post_group_call_summary(
    db: AsyncSession, group: GroupDm, call: GroupCall
) -> None:
    """群组通话结束时写入 call 卡片；同一通话只写一次。"""
    nonce = f"call-summary:{call.id}"
    existing = await db.scalar(
        select(GroupDmMessage).where(GroupDmMessage.client_nonce == nonce)
    )
    if existing is not None:
        return
    ended = call.ended_at or utcnow()
    duration = 0
    if call.created_at is not None:
        try:
            duration = int(max(0.0, (ended - call.created_at).total_seconds()))
        except TypeError:
            duration = 0
    rows = (
        await db.scalars(
            select(GroupCallParticipant)
            .where(GroupCallParticipant.call_id == call.id)
            .order_by(GroupCallParticipant.joined_at)
        )
    ).all()
    user_ids = [row.user_id for row in rows] or [call.started_by]
    users = {
        user.id: user
        for user in (await db.scalars(select(User).where(User.id.in_(user_ids)))).all()
    }
    participants = []
    for row in rows:
        uid = row.user_id
        leave = row.left_at or ended
        try:
            participant_duration = int(
                max(0.0, (leave - row.joined_at).total_seconds())
            )
        except TypeError:
            participant_duration = 0
        participants.append(
            {
                "id": uid,
                "name": users[uid].display_name if uid in users else "已注销用户",
                "color": users[uid].avatar_color if uid in users else 0x808080,
                "duration_secs": participant_duration,
            }
        )
    if not participants:
        participants.append(
            {
                "id": call.started_by,
                "name": (
                    users[call.started_by].display_name
                    if call.started_by in users
                    else "已注销用户"
                ),
                "color": (
                    users[call.started_by].avatar_color
                    if call.started_by in users
                    else 0x808080
                ),
                "duration_secs": duration,
            }
        )
    label = "群组视频通话" if call.kind == "video" else "群组语音通话"
    message = GroupDmMessage(
        id=new_id(),
        group_id=group.id,
        author_id=call.started_by,
        content=label,
        msg_type="call",
        payload={
            "call_id": call.id,
            "kind": call.kind,
            "outcome": "connected",
            "duration_secs": duration,
            "participants": participants,
        },
        client_nonce=nonce,
    )
    db.add(message)
    await db.flush()
    data = await _message_out(db, message)
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_MESSAGE_CREATE, data)


@router.get("/group-dms/{group_id}/call")
async def get_group_call(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        return {"call": None}
    return {"call": await _call_payload(db, call)}


@router.post("/group-dms/{group_id}/call")
async def start_group_call(
    group_id: str,
    body: GroupCallIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    created = False
    if call is None:
        call = GroupCall(
            id=new_id(), group_id=group.id, kind=body.kind, started_by=user.id
        )
        db.add(call)
        await db.flush()
        for member in await _members(db, group.id):
            if member.id != user.id:
                db.add(GroupCallInvite(call_id=call.id, user_id=member.id))
        await db.flush()
        created = True
    joined = await _join_call(db, group, call, user)
    await _broadcast_call(
        db,
        group,
        call,
        Event.GROUP_CALL_START if created else Event.GROUP_CALL_UPDATE,
    )
    return joined


@router.post("/group-dms/{group_id}/call/join")
async def join_group_call(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        raise not_found("通话")
    joined = await _join_call(db, group, call, user)
    await _broadcast_call(db, group, call, Event.GROUP_CALL_UPDATE)
    return joined


@router.patch(
    "/group-dms/{group_id}/call/state",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def update_call_state(
    group_id: str,
    body: GroupCallStateIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        raise not_found("通话")
    participant = await db.get(GroupCallParticipant, (call.id, user.id))
    if participant is None or participant.left_at is not None:
        raise not_found("参与者")
    participant.mic_on = body.mic
    participant.camera_on = body.camera
    participant.screen_on = body.screen
    participant.deaf = body.deaf
    await db.commit()
    await _broadcast_call(db, group, call, Event.GROUP_CALL_UPDATE)


@router.post("/group-dms/{group_id}/call/decline")
async def decline_group_call(
    group_id: str,
    body: GroupCallDeclineIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        raise not_found("通话")
    invite = await db.get(GroupCallInvite, (call.id, user.id))
    if invite is not None and invite.state == "pending":
        invite.state = body.reason
        invite.responded_at = utcnow()
        await db.commit()
    return {"call": await _call_payload(db, call)}


@router.post("/group-dms/{group_id}/call/leave")
async def leave_group_call(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        return {"call": None}
    participant = await db.get(GroupCallParticipant, (call.id, user.id))
    if participant is not None:
        participant.left_at = utcnow()
        await db.commit()
    remaining = (
        await db.scalars(
            select(GroupCallParticipant).where(
                GroupCallParticipant.call_id == call.id,
                GroupCallParticipant.left_at.is_(None),
            )
        )
    ).all()
    if not remaining:
        call.state = "ended"
        call.ended_at = utcnow()
        await _post_group_call_summary(db, group, call)
        await db.commit()
        await _broadcast_call(db, group, call, Event.GROUP_CALL_END)
    else:
        await _broadcast_call(db, group, call, Event.GROUP_CALL_UPDATE)
    return {"call": await _call_payload(db, call)}


@router.post("/group-dms/{group_id}/call/end")
async def end_group_call(
    group_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        return {"call": None}
    if call.started_by != user.id and group.owner_id != user.id:
        raise not_found("通话")
    call.state = "ended"
    call.ended_at = utcnow()
    await _post_group_call_summary(db, group, call)
    await db.commit()
    await _broadcast_call(db, group, call, Event.GROUP_CALL_END)
    return {"call": await _call_payload(db, call)}


@router.patch(
    "/group-dms/{group_id}/call/participants/{user_id}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def mute_call_participant(
    group_id: str,
    user_id: str,
    body: GroupCallParticipantIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        raise not_found("通话")
    if call.started_by != user.id and group.owner_id != user.id:
        raise not_found("通话")
    participant = await db.get(GroupCallParticipant, (call.id, user_id))
    if participant is None or participant.left_at is not None:
        raise not_found("参与者")
    participant.muted = body.muted
    await db.commit()
    await _broadcast_call(db, group, call, Event.GROUP_CALL_UPDATE)


@router.delete(
    "/group-dms/{group_id}/call/participants/{user_id}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def remove_call_participant(
    group_id: str,
    user_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    call = await _active_call(db, group.id)
    if call is None:
        raise not_found("通话")
    if call.started_by != user.id and group.owner_id != user.id:
        raise not_found("通话")
    if user_id == user.id:
        raise not_found("参与者")
    participant = await db.get(GroupCallParticipant, (call.id, user_id))
    if participant is None:
        return
    participant.left_at = utcnow()
    await db.commit()
    await bus.to_user(
        user_id,
        Event.GROUP_CALL_KICKED,
        {"call_id": call.id, "group_id": group.id, "user_id": user_id},
    )
    remaining = (
        await db.scalars(
            select(GroupCallParticipant).where(
                GroupCallParticipant.call_id == call.id,
                GroupCallParticipant.left_at.is_(None),
            )
        )
    ).all()
    if not remaining:
        call.state = "ended"
        call.ended_at = utcnow()
        await _post_group_call_summary(db, group, call)
        await db.commit()
        await _broadcast_call(db, group, call, Event.GROUP_CALL_END)
    else:
        await _broadcast_call(db, group, call, Event.GROUP_CALL_UPDATE)


@router.patch("/group-dms/{group_id}")
async def rename_group(
    group_id: str,
    body: GroupUpdate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    actor = await db.get(GroupDmMember, (group.id, user.id))
    if not await _can_edit_info(db, group, actor, user.id):
        raise not_found("群组私信")
    group.name = body.name.strip()
    await db.commit()
    summary = await _summary(db, group, user.id)
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    await db.commit()
    return summary


@router.patch("/group-dms/{group_id}/announcement")
async def update_group_announcement(
    group_id: str,
    body: GroupAnnouncementUpdate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    """群主设置或清空群公告；非群主按 404 处理。"""
    group = await _require_group(db, group_id, user.id)
    actor = await db.get(GroupDmMember, (group.id, user.id))
    if not await _can_edit_info(db, group, actor, user.id):
        raise not_found("群组私信")
    text = body.text.strip()
    group.announcement = text
    group.announcement_by = user.id if text else None
    group.announcement_updated_at = utcnow() if text else None
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(
            db,
            "user",
            member.id,
            Event.GROUP_DM_UPDATE,
            await _summary(db, group, member.id),
        )
    await db.commit()
    return await _summary(db, group, user.id)


@router.patch("/group-dms/{group_id}/permissions")
async def update_group_permissions(
    group_id: str,
    body: GroupPermissionsUpdate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    """群主切换群组权限位。"""
    group = await _require_group(db, group_id, user.id)
    if group.owner_id != user.id:
        raise not_found("群组私信")
    if body.admin_can_manage_members is not None:
        group.admin_can_manage_members = body.admin_can_manage_members
    if body.admin_can_edit_info is not None:
        group.admin_can_edit_info = body.admin_can_edit_info
    if body.members_can_add is not None:
        group.members_can_add = body.members_can_add
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(
            db,
            "user",
            member.id,
            Event.GROUP_DM_UPDATE,
            await _summary(db, group, member.id),
        )
    await db.commit()
    return await _summary(db, group, user.id)


@router.post("/group-dms/{group_id}/roles", status_code=status.HTTP_201_CREATED)
async def create_group_role(
    group_id: str,
    body: GroupRoleCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    if group.owner_id != user.id:
        raise not_found("群组私信")
    count = await db.scalar(
        select(func.count()).select_from(GroupRole).where(GroupRole.group_id == group.id)
    )
    if (count or 0) >= 10:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "最多 10 个自定义角色", "name")
    role = GroupRole(
        group_id=group.id,
        name=body.name.strip(),
        color=body.color,
        position=int(count or 0),
        can_manage_members=body.can_manage_members,
        can_edit_info=body.can_edit_info,
    )
    db.add(role)
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    await db.commit()
    return await _summary(db, group, user.id)


@router.patch("/group-dms/{group_id}/roles/{role_id}")
async def update_group_role(
    group_id: str,
    role_id: str,
    body: GroupRoleUpdate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    if group.owner_id != user.id:
        raise not_found("群组私信")
    role = await db.get(GroupRole, role_id)
    if role is None or role.group_id != group.id:
        raise not_found("角色")
    if body.name is not None:
        role.name = body.name.strip()
    if body.color is not None:
        role.color = body.color
    if body.can_manage_members is not None:
        role.can_manage_members = body.can_manage_members
    if body.can_edit_info is not None:
        role.can_edit_info = body.can_edit_info
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    await db.commit()
    return await _summary(db, group, user.id)


@router.delete("/group-dms/{group_id}/roles/{role_id}", status_code=status.HTTP_204_NO_CONTENT)
async def delete_group_role(
    group_id: str,
    role_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    if group.owner_id != user.id:
        raise not_found("群组私信")
    role = await db.get(GroupRole, role_id)
    if role is None or role.group_id != group.id:
        raise not_found("角色")
    members = (
        await db.scalars(select(GroupDmMember).where(GroupDmMember.group_id == group.id))
    ).all()
    for member in members:
        if member.group_role_id == role.id:
            member.group_role_id = None
    await db.delete(role)
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    await db.commit()


@router.patch("/group-dms/{group_id}/members/{user_id}/custom-role")
async def assign_group_custom_role(
    group_id: str,
    user_id: str,
    body: GroupMemberCustomRole,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    if group.owner_id != user.id:
        raise not_found("群组私信")
    target = await db.get(GroupDmMember, (group.id, user_id))
    if target is None:
        raise not_found("成员")
    if body.role_id:
        role = await db.get(GroupRole, body.role_id)
        if role is None or role.group_id != group.id:
            raise not_found("角色")
        target.group_role_id = role.id
    else:
        target.group_role_id = None
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    await db.commit()
    return await _summary(db, group, user.id)


@router.patch("/group-dms/{group_id}/members/{user_id}/role")
async def set_group_member_role(
    group_id: str,
    user_id: str,
    body: GroupMemberRoleIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    """群主设置/取消管理员；群主角色不可修改。"""
    group = await _require_group(db, group_id, user.id)
    if group.owner_id != user.id:
        raise not_found("群组私信")
    if user_id == group.owner_id:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "群主角色不可修改", "role")
    target = await db.get(GroupDmMember, (group.id, user_id))
    if target is None:
        raise not_found("成员")
    target.role = body.role
    await db.flush()
    for member in await _members(db, group.id):
        outbox.queue(
            db,
            "user",
            member.id,
            Event.GROUP_DM_UPDATE,
            await _summary(db, group, member.id),
        )
    await db.commit()
    return await _summary(db, group, user.id)


@router.post("/group-dms/{group_id}/members", status_code=status.HTTP_201_CREATED)
async def add_members(
    group_id: str,
    body: GroupMembersIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    actor = await db.get(GroupDmMember, (group.id, user.id))
    if not await _can_manage_members(db, group, actor, user.id) and not group.members_can_add:
        raise not_found("群组私信")
    existing = {member.id for member in await _members(db, group.id)}
    if len(existing) + len([uid for uid in body.user_ids if uid not in existing]) > MAX_MEMBERS:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, f"最多 {MAX_MEMBERS} 人", "user_ids")
    users = (await db.scalars(select(User).where(User.id.in_(body.user_ids)))).all()
    added = 0
    for target in users:
        if target.id in existing:
            continue
        db.add(GroupDmMember(group_id=group.id, user_id=target.id))
        added += 1
    await db.flush()
    summary = await _summary(db, group, user.id)
    for member in await _members(db, group.id):
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    await db.commit()
    _ = added
    return summary


@router.delete("/group-dms/{group_id}/members/{user_id}", status_code=status.HTTP_204_NO_CONTENT)
async def remove_member(
    group_id: str,
    user_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    target = await db.get(GroupDmMember, (group.id, user_id))
    if target is None:
        return
    if user.id != user_id:
        actor = await db.get(GroupDmMember, (group.id, user.id))
        if group.owner_id == user.id:
            pass
        elif (
            await _can_manage_members(db, group, actor, user.id)
            and target.user_id != group.owner_id
            and target.role != "admin"
        ):
            pass
        else:
            raise not_found("群组私信")
    await db.delete(target)
    await db.flush()
    remaining = await _members(db, group.id)
    if not remaining:
        await db.delete(group)
        await db.commit()
        return
    if group.owner_id == user_id:
        group.owner_id = remaining[0].id
    for member in remaining:
        outbox.queue(db, "user", member.id, Event.GROUP_DM_UPDATE, await _summary(db, group, member.id))
    outbox.queue(db, "user", user_id, Event.GROUP_DM_REMOVE, {"id": group.id})
    await db.commit()


@router.patch("/group-dms/{group_id}/messages/{message_id}")
async def edit_message(
    group_id: str,
    message_id: str,
    body: GroupMessageUpdate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    group = await _require_group(db, group_id, user.id)
    message = await db.get(GroupDmMessage, message_id)
    if message is None or message.group_id != group.id or message.deleted_at is not None:
        raise not_found("消息")
    if message.author_id != user.id:
        raise not_found("消息")
    if body.content != message.content:
        db.add(
            GroupDmMessageEdit(
                id=new_id(),
                message_id=message.id,
                content=message.content,
                edited_by=user.id,
            )
        )
    message.content = body.content
    message.edited_at = utcnow()
    message.version += 1
    await db.commit()
    data = await _message_out(db, message, user.id)
    for member in await _members(db, group.id):
        outbox.queue(
            db,
            "user",
            member.id,
            Event.GROUP_DM_MESSAGE_UPDATE,
            {"message": data, "group_id": group.id},
        )
    await db.commit()
    return data


@router.get("/group-dms/{group_id}/messages/{message_id}/edits")
async def group_message_edits(
    group_id: str,
    message_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    group = await _require_group(db, group_id, user.id)
    message = await db.get(GroupDmMessage, message_id)
    if message is None or message.group_id != group.id:
        raise not_found("消息")
    rows = (
        await db.scalars(
            select(GroupDmMessageEdit)
            .where(GroupDmMessageEdit.message_id == message_id)
            .order_by(GroupDmMessageEdit.id.desc())
        )
    ).all()
    return [
        {
            "content": row.content,
            "edited_by": row.edited_by,
            "created_at": _iso(row.created_at),
        }
        for row in rows
    ]


@router.delete(
    "/group-dms/{group_id}/messages/{message_id}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def delete_message(
    group_id: str,
    message_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    message = await db.get(GroupDmMessage, message_id)
    if message is None or message.group_id != group.id:
        raise not_found("消息")
    if message.author_id != user.id and group.owner_id != user.id:
        raise not_found("消息")
    message.deleted_at = utcnow()
    await db.commit()
    for member in await _members(db, group.id):
        outbox.queue(
            db,
            "user",
            member.id,
            Event.GROUP_DM_MESSAGE_DELETE,
            {"id": message.id, "group_id": group.id},
        )
    await db.commit()


@router.post(
    "/group-dms/{group_id}/messages/{message_id}/reactions",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def add_reaction(
    group_id: str,
    message_id: str,
    body: GroupReactionIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    message = await db.get(GroupDmMessage, message_id)
    if message is None or message.group_id != group.id or message.deleted_at is not None:
        raise not_found("消息")
    existing = await db.get(GroupDmReaction, (message_id, user.id, body.emoji))
    if existing is None:
        db.add(
            GroupDmReaction(
                group_message_id=message_id, user_id=user.id, emoji=body.emoji
            )
        )
        await db.commit()
        for member in await _members(db, group.id):
            await bus.to_user(
                member.id,
                Event.MESSAGE_REACTION_ADD,
                {"message_id": message_id, "emoji": body.emoji, "user_id": user.id},
            )


@router.delete(
    "/group-dms/{group_id}/messages/{message_id}/reactions/{emoji}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def remove_reaction(
    group_id: str,
    message_id: str,
    emoji: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    group = await _require_group(db, group_id, user.id)
    message = await db.get(GroupDmMessage, message_id)
    if message is None or message.group_id != group.id:
        raise not_found("消息")
    existing = await db.get(GroupDmReaction, (message_id, user.id, emoji))
    if existing is not None:
        await db.delete(existing)
        await db.commit()
        for member in await _members(db, group.id):
            await bus.to_user(
                member.id,
                Event.MESSAGE_REACTION_REMOVE,
                {"message_id": message_id, "emoji": emoji, "user_id": user.id},
            )


__all__ = ["router"]

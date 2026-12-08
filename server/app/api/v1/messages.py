import asyncio
import logging
from dataclasses import dataclass
from pathlib import Path

from fastapi import APIRouter, Depends, Query, status
from sqlalchemy import select
from sqlalchemy.exc import IntegrityError
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import SessionLocal, get_db, utcnow
from app.deps import bot_install, current_user, principal
from app.errors import ApiError, ErrorCode, bad_request, conflict, forbidden, not_found
from app.ids import new_id
from app.models import (
    Attachment,
    BotToken,
    Channel,
    ChannelUserState,
    DmChannel,
    DmMessage,
    Message,
    MessageEdit,
    Poll,
    PollOption,
    PollVote,
    Reaction,
    ReadState,
    Server,
    ServerMember,
    User,
)
from app.ops import MESSAGES_TOTAL
from app.realtime import outbox
from app.realtime.bus import bus
from app.realtime.events import Event
from app.schemas.message import (
    MessageCreate,
    MessageOut,
    MessagePatch,
    ReactionIn,
    TranscriptPatch,
    VoiceTagsPatch,
)
from app.services import automod, catalog, link_preview, notifications, ratelimit, social
from app.services import dm as dm_service
from app.services.permissions import effective_permissions
from app.services.storage import storage

router = APIRouter(tags=["messages"])
log = logging.getLogger("server.link_preview")


def _can_embed(perms: set[str]) -> bool:
    return "EMBED_LINKS" in perms or "ADMINISTRATOR" in perms


@dataclass
class MessageContext:
    message: Message
    channel: Channel
    perms: set[str]
    user: User
    member: ServerMember

    def require(self, permission: str) -> None:
        if permission not in self.perms:
            raise forbidden(permission)

    @property
    def is_author(self) -> bool:
        return self.message.author_id == self.user.id


async def _load_message(db: AsyncSession, message_id: str, user: User) -> MessageContext:
    msg = await db.get(Message, message_id)
    if msg is None or msg.deleted_at is not None:
        raise not_found("消息")
    channel = await db.get(Channel, msg.channel_id)
    if channel is None:
        raise not_found("消息")
    member = await db.scalar(
        select(ServerMember).where(ServerMember.server_id == channel.server_id, ServerMember.user_id == user.id)
    )
    if member is None:
        raise not_found("消息")
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("消息")
    return MessageContext(
        message=msg, channel=channel, perms=perms, user=user, member=member
    )


def _timeout_error(member: ServerMember) -> str | None:
    until = member.timeout_until
    if until is None:
        return None
    now = utcnow()
    if until.tzinfo is None:
        until = until.replace(tzinfo=now.tzinfo)
    remaining = (until - now).total_seconds()
    if remaining <= 0:
        return None
    minutes = max(1, int(remaining // 60) + 1)
    return f"你已被禁言，还需等待约 {minutes} 分钟"


async def serialize(db: AsyncSession, msgs: list[Message], viewer_id: str) -> list[MessageOut]:
    """批量序列化：作者 / 回应 / 附件各查一次，避免 N+1。"""
    if not msgs:
        return []

    author_ids = {m.author_id for m in msgs}
    users = {u.id: u for u in (await db.scalars(select(User).where(User.id.in_(author_ids)))).all()}
    msg_ids = [m.id for m in msgs]
    reactions = (await db.scalars(select(Reaction).where(Reaction.message_id.in_(msg_ids)))).all()
    attachments = (await db.scalars(select(Attachment).where(Attachment.message_id.in_(msg_ids)))).all()
    polls = list((await db.scalars(select(Poll).where(Poll.message_id.in_(msg_ids)))).all())
    poll_options = (
        list(
            (
                await db.scalars(
                    select(PollOption)
                    .where(PollOption.poll_id.in_([p.id for p in polls] or [""]))
                    .order_by(PollOption.position)
                )
            ).all()
        )
        if polls
        else []
    )
    poll_votes = (
        list((await db.scalars(select(PollVote).where(PollVote.poll_id.in_([p.id for p in polls])))).all())
        if polls
        else []
    )
    votes_by_option: dict[str, int] = {}
    mine: set[str] = set()
    for vote in poll_votes:
        votes_by_option[vote.option_id] = votes_by_option.get(vote.option_id, 0) + 1
        if vote.user_id == viewer_id:
            mine.add(vote.option_id)
    poll_by_message = {p.message_id: p for p in polls}
    poll_payload: dict[str, dict] = {}
    for poll in polls:
        options = [
            {
                "id": option.id,
                "label": option.label,
                "position": option.position,
                "votes": votes_by_option.get(option.id, 0),
                "me": option.id in mine,
            }
            for option in poll_options
            if option.poll_id == poll.id
        ]
        poll_payload[poll.message_id] = {
            "id": poll.id,
            "question": poll.question,
            "multi": poll.multi,
            "closed": poll.closed,
            "created_by": poll.created_by,
            "total_votes": sum(option["votes"] for option in options),
            "options": options,
        }

    reaction_map: dict[str, dict[str, dict]] = {}
    for r in reactions:
        bucket = reaction_map.setdefault(r.message_id, {})
        item = bucket.setdefault(r.emoji, {"emoji": r.emoji, "count": 0, "me": False})
        item["count"] += 1
        if r.user_id == viewer_id:
            item["me"] = True

    attachment_map: dict[str, list[dict]] = {}
    for a in attachments:
        if not a.message_id:
            continue
        item = {
            "id": a.id,
            "filename": a.filename,
            "mime": a.mime,
            "size": a.size,
            "url": storage.url_for(a.storage_key),
        }
        if a.thumb_storage_key:
            item["thumbnail_url"] = storage.url_for(a.thumb_storage_key)
        attachment_map.setdefault(a.message_id, []).append(item)

    out: list[MessageOut] = []
    for m in msgs:
        author = users.get(m.author_id)
        out.append(
            MessageOut(
                id=m.id,
                channel_id=m.channel_id,
                author={
                    "id": m.author_id,
                    "name": author.display_name if author else "已注销用户",
                    "color": author.avatar_color if author else 0x808080,
                    "bot": bool(author.is_bot) if author else False,
                },
                content=m.content,
                type=m.msg_type,
                payload=m.payload,
                reply_to=m.reply_to,
                client_nonce=m.client_nonce,
                pinned=m.pinned,
                edited_at=m.edited_at.isoformat() if m.edited_at else None,
                created_at=m.created_at.isoformat(),
                reactions=list(reaction_map.get(m.id, {}).values()),
                attachments=attachment_map.get(m.id, []),
                poll=poll_payload.get(m.id) if m.id in poll_by_message else None,
            )
        )
    return out


@router.get("/channels/{channel_id}/messages")
async def list_messages(
    channel_id: str,
    before: str | None = None,
    after: str | None = None,
    limit: int = Query(default=50, le=100),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    channel = await db.get(Channel, channel_id)
    if channel is None:
        raise not_found("频道")
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("频道")

    stmt = select(Message).where(Message.channel_id == channel_id, Message.deleted_at.is_(None))
    if before:
        stmt = stmt.where(Message.id < before)
    if after:
        stmt = stmt.where(Message.id > after)
    ordering = Message.id.asc() if after else Message.id.desc()
    rows = list((await db.scalars(stmt.order_by(ordering).limit(limit + 1))).all())
    has_more = len(rows) > limit
    rows = rows[:limit]
    if not after:
        rows.reverse()  # 统一按时间正序返回

    return {"items": await serialize(db, rows, user.id), "has_more": has_more}


@router.get("/channels/{channel_id}/messages/export")
async def export_channel_messages(
    channel_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    """导出频道全部未删除消息；只读接口，结构复用消息列表序列化。"""
    channel = await db.get(Channel, channel_id)
    if channel is None:
        raise not_found("频道")
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("频道")
    rows = list(
        (
            await db.scalars(
                select(Message)
                .where(Message.channel_id == channel.id, Message.deleted_at.is_(None))
                .order_by(Message.id.asc())
            )
        ).all()
    )
    items = await serialize(db, rows, user.id)
    return {
        "export_version": 1,
        "kind": "channel",
        "exported_at": utcnow().isoformat(),
        "target": {"id": channel.id, "name": channel.name, "topic": channel.topic},
        "message_count": len(items),
        "messages": [item.model_dump() for item in items],
    }


@router.post("/channels/{channel_id}/messages", status_code=status.HTTP_201_CREATED)
async def send_message(
    channel_id: str,
    body: MessageCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(principal),
    install: BotToken | None = Depends(bot_install),
) -> MessageOut:
    channel = await db.get(Channel, channel_id)
    if channel is None:
        raise not_found("频道")
    # Bot 安装级校验：令牌只能用于安装它的服务器，且不能超过授予权限
    if install is not None:
        if install.server_id != channel.server_id:
            raise not_found("频道")
        if install.permissions is not None:
            required = {"SEND_MESSAGES"}
            if body.attachment_ids or body.voice_duration_ms is not None:
                required.add("ATTACH_FILES")
            missing = required - set(install.permissions)
            if missing:
                raise forbidden(sorted(missing)[0])
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("频道")
    if "SEND_MESSAGES" not in perms:
        raise forbidden("SEND_MESSAGES")
    # 文本、语音与 Stage 频道都承载文字聊天；论坛频道使用帖子而非消息。
    if channel.kind not in {"text", "voice", "stage"}:
        raise conflict("该频道不接受消息", "kind")

    server = await db.get(Server, channel.server_id)
    if server is not None and server.verification_level > 0:
        if not user.email_verified:
            raise ApiError(
                403,
                ErrorCode.FORBIDDEN,
                "该服务器要求验证邮箱后才能发言",
                "verification",
            )
        created = user.created_at
        now = utcnow()
        if created.tzinfo is None:
            created = created.replace(tzinfo=now.tzinfo)
        age_minutes = (now - created).total_seconds() / 60
        required = 5 if server.verification_level == 2 else 10 if server.verification_level >= 3 else 0
        if age_minutes < required:
            raise ApiError(
                403,
                ErrorCode.FORBIDDEN,
                f"该服务器要求账号满 {required} 分钟后才能发言",
                "verification",
            )

    member = await db.scalar(
        select(ServerMember).where(
            ServerMember.server_id == channel.server_id,
            ServerMember.user_id == user.id,
        )
    )
    if member is not None and (reason := _timeout_error(member)):
        raise ApiError(403, ErrorCode.FORBIDDEN, reason, "timeout")

    if (
        channel.slowmode_seconds > 0
        and "MANAGE_MESSAGES" not in perms
        and "MANAGE_CHANNELS" not in perms
    ):
        last_at = await db.scalar(
            select(Message.created_at)
            .where(
                Message.channel_id == channel.id,
                Message.author_id == user.id,
                Message.deleted_at.is_(None),
            )
            .order_by(Message.id.desc())
            .limit(1)
        )
        if last_at is not None:
            now = utcnow()
            if last_at.tzinfo is None:
                last_at = last_at.replace(tzinfo=now.tzinfo)
            elapsed = (now - last_at).total_seconds()
            remaining = channel.slowmode_seconds - elapsed
            if remaining > 0:
                retry_after = max(1, int(remaining) + 1)
                raise ApiError(
                    429,
                    ErrorCode.RATE_LIMITED,
                    f"慢速模式：还需等待 {retry_after} 秒",
                    extra={"retry_after": retry_after},
                    headers={"Retry-After": str(retry_after)},
                )

    ratelimit.check(
        f"msg:{user.id}", settings.rate_limit_messages, settings.rate_limit_window_seconds
    )
    if body.client_nonce:
        existing = await db.scalar(select(Message).where(Message.client_nonce == body.client_nonce))
        if existing is not None:
            return (await serialize(db, [existing], user.id))[0]

    if not body.content.strip() and not body.attachment_ids and not body.sticker_id and not body.gif_id:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "消息不能为空", "content")
    if sum(bool(value) for value in (body.attachment_ids, body.sticker_id, body.gif_id)) > 1:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "附件、贴纸、GIF 只能选一种", "content")

    # 自动审核：block 直接拒绝且不落库
    scan = await automod.scan(
        db,
        channel.server_id,
        body.content,
        user_id=user.id,
        channel_id=channel.id,
        category_id=channel.category_id,
    )
    if scan.is_blocked:
        assert scan.blocked is not None
        raise ApiError(
            422,
            ErrorCode.AUTOMOD_BLOCKED,
            f"消息被自动审核拦截：{scan.blocked.rule_name}",
            "content",
            extra={"rule_id": scan.blocked.rule_id, "matched_keyword": scan.blocked.keyword},
        )

    msg_type = "text"
    payload: dict | None = None
    if body.voice_duration_ms is not None:
        if len(body.attachment_ids) != 1:
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, "语音消息需要且只能有一个音频附件", "voice_duration_ms")
        msg_type = "voice"
        payload = {
            "duration_ms": body.voice_duration_ms,
            "waveform": [max(0, min(100, value)) for value in body.voice_waveform[:64]],
        }
    elif body.attachment_ids:
        msg_type = "attachment"
        payload = {"attachment_ids": body.attachment_ids}
    elif body.sticker_id:
        try:
            sticker = catalog.sticker_out({"id": body.sticker_id})
        except KeyError:
            raise not_found("贴纸") from None
        msg_type = "sticker"
        payload = {"sticker": sticker}
    elif body.gif_id:
        try:
            gif = catalog.gif_out(body.gif_id)
        except KeyError:
            raise not_found("GIF") from None
        msg_type = "gif"
        payload = {"gif": gif}

    viewer_id = user.id
    message = Message(
        id=new_id(),
        channel_id=channel.id,
        author_id=user.id,
        content=body.content,
        reply_to=body.reply_to,
        msg_type=msg_type,
        payload=payload,
        client_nonce=body.client_nonce,
    )
    db.add(message)
    try:
        await db.flush()
    except IntegrityError:
        await db.rollback()
        existing = (
            await db.scalar(select(Message).where(Message.client_nonce == body.client_nonce))
            if body.client_nonce
            else None
        )
        if existing is None:
            raise
        return (await serialize(db, [existing], viewer_id))[0]

    for att_id in body.attachment_ids:
        att = await db.get(Attachment, att_id)
        if att is not None and att.owner_id == user.id and att.message_id is None:
            att.message_id = message.id

    # 发消息顺带把自己读到最新
    state = await db.get(ChannelUserState, (user.id, channel.id))
    if state is None:
        db.add(ChannelUserState(user_id=user.id, channel_id=channel.id, last_read_message_id=message.id))
    else:
        state.last_read_message_id = message.id
    read = await db.get(ReadState, (channel.id, user.id))
    if read is not None:
        read.last_read_message_id = message.id
    outbox.queue(
        db,
        "user",
        user.id,
        Event.CHANNEL_READ,
        {"channel_id": channel.id, "last_read_message_id": message.id},
    )
    outbox.queue(
        db,
        "server",
        channel.server_id,
        Event.READ_RECEIPT,
        {
            "channel_id": channel.id,
            "user_id": user.id,
            "last_read_message_id": message.id,
        },
    )

    await notifications.channel_mentions(
        db, message, channel, user, can_everyone="MENTION_EVERYONE" in perms
    )
    try:
        await db.commit()
    except IntegrityError:
        # 并发同 client_nonce：唯一索引兜底，回滚后返回已存在那条
        await db.rollback()
        existing = (
            await db.scalar(select(Message).where(Message.client_nonce == body.client_nonce))
            if body.client_nonce
            else None
        )
        if existing is None:
            raise
        return (await serialize(db, [existing], viewer_id))[0]

    MESSAGES_TOTAL.labels("channel").inc()
    out = (await serialize(db, [message], user.id))[0]
    if scan.warnings:
        out.warnings = [{"rule": w.rule_name, "keyword": w.keyword, "rule_id": w.rule_id} for w in scan.warnings]
    data = out.model_dump()
    data["server_id"] = channel.server_id
    await bus.to_server(channel.server_id, Event.MESSAGE_CREATE, data)
    if settings.link_preview_enabled and _can_embed(perms):
        asyncio.create_task(_apply_link_preview(message.id))
    return out


@router.get("/messages/{message_id}", response_model=MessageOut)
async def get_message(
    message_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> MessageOut:
    ctx = await _load_message(db, message_id, user)
    return (await serialize(db, [ctx.message], user.id))[0]


@router.patch("/messages/{message_id}", response_model=MessageOut)
async def edit_message(
    message_id: str,
    body: MessagePatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> MessageOut:
    ctx = await _load_message(db, message_id, user)
    if not ctx.is_author and "MANAGE_MESSAGES" not in ctx.perms:
        raise forbidden("MANAGE_MESSAGES")
    if body.version is not None and body.version != ctx.message.version:
        raise conflict("消息已被修改，请刷新", "version")

    scan = await automod.scan(
        db,
        ctx.channel.server_id,
        body.content,
        user_id=user.id,
        channel_id=ctx.channel.id,
        category_id=ctx.channel.category_id,
        apply_rate=False,
    )
    if scan.is_blocked:
        assert scan.blocked is not None
        raise ApiError(
            422,
            ErrorCode.AUTOMOD_BLOCKED,
            f"消息被自动审核拦截：{scan.blocked.rule_name}",
            "content",
            extra={"rule_id": scan.blocked.rule_id, "matched_keyword": scan.blocked.keyword},
        )

    changed = body.content != ctx.message.content
    if changed:
        db.add(
            MessageEdit(
                id=new_id(),
                message_id=ctx.message.id,
                content=ctx.message.content,
                edited_by=user.id,
            )
        )
        ctx.message.content = body.content
        ctx.message.edited_at = utcnow()
        ctx.message.version += 1
        if ctx.message.payload and "embeds" in ctx.message.payload:
            payload = dict(ctx.message.payload)
            payload.pop("embeds", None)
            ctx.message.payload = payload or None
        await db.commit()

    out = (await serialize(db, [ctx.message], user.id))[0]
    if scan.warnings:
        out.warnings = [
            {"rule": w.rule_name, "keyword": w.keyword, "rule_id": w.rule_id} for w in scan.warnings
        ]
    await bus.to_server(
        ctx.channel.server_id,
        Event.MESSAGE_UPDATE,
        {"message": out.model_dump(), "channel_id": ctx.channel.id},
    )
    if changed and settings.link_preview_enabled and _can_embed(ctx.perms):
        asyncio.create_task(_apply_link_preview(ctx.message.id))
    return out


@router.put("/messages/{message_id}/transcript", response_model=MessageOut)
async def update_transcript(
    message_id: str,
    body: TranscriptPatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> MessageOut:
    ctx = await _load_message(db, message_id, user)
    if not ctx.is_author and "MANAGE_MESSAGES" not in ctx.perms:
        raise forbidden("MANAGE_MESSAGES")
    if ctx.message.msg_type != "voice":
        raise bad_request("只有语音消息可以编辑转写", "message_id")
    payload = dict(ctx.message.payload or {})
    transcript = body.transcript.strip()
    if payload.get("transcript", "") == transcript:
        return (await serialize(db, [ctx.message], user.id))[0]
    payload["transcript"] = transcript
    ctx.message.payload = payload
    ctx.message.version += 1
    ctx.message.edited_at = utcnow()
    await db.commit()
    out = (await serialize(db, [ctx.message], user.id))[0]
    await bus.to_server(
        ctx.channel.server_id,
        Event.MESSAGE_UPDATE,
        {"message": out.model_dump(), "channel_id": ctx.channel.id},
    )
    return out


@router.put("/messages/{message_id}/voice-tags", response_model=MessageOut)
async def update_voice_tags(
    message_id: str,
    body: VoiceTagsPatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> MessageOut:
    ctx = await _load_message(db, message_id, user)
    if not ctx.is_author and "MANAGE_MESSAGES" not in ctx.perms:
        raise forbidden("MANAGE_MESSAGES")
    if ctx.message.msg_type != "voice":
        raise bad_request("只有语音消息可以设置标签", "message_id")
    cleaned: list[str] = []
    for tag in body.tags:
        value = tag.strip()
        if value and value not in cleaned:
            if len(value) > 12:
                raise bad_request("标签不能超过 12 个字符", "tags")
            cleaned.append(value)
    payload = dict(ctx.message.payload or {})
    if (payload.get("tags") or []) == cleaned:
        return (await serialize(db, [ctx.message], user.id))[0]
    payload["tags"] = cleaned
    ctx.message.payload = payload
    ctx.message.version += 1
    ctx.message.edited_at = utcnow()
    await db.commit()
    out = (await serialize(db, [ctx.message], user.id))[0]
    await bus.to_server(
        ctx.channel.server_id,
        Event.MESSAGE_UPDATE,
        {"message": out.model_dump(), "channel_id": ctx.channel.id},
    )
    return out


@router.delete("/messages/{message_id}", status_code=status.HTTP_204_NO_CONTENT)
async def delete_message(
    message_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> None:
    ctx = await _load_message(db, message_id, user)
    if not ctx.is_author and "MANAGE_MESSAGES" not in ctx.perms:
        raise forbidden("MANAGE_MESSAGES")
    ctx.message.deleted_at = utcnow()
    await db.commit()
    await bus.to_server(
        ctx.channel.server_id,
        Event.MESSAGE_DELETE,
        {"id": message_id, "channel_id": ctx.channel.id},
    )


@router.get("/messages/{message_id}/edits")
async def edit_history(
    message_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> list[dict]:
    await _load_message(db, message_id, user)  # 权限门禁
    rows = (
        await db.scalars(
            select(MessageEdit).where(MessageEdit.message_id == message_id).order_by(MessageEdit.id.desc())
        )
    ).all()
    return [{"content": r.content, "edited_by": r.edited_by, "created_at": r.created_at.isoformat()} for r in rows]


@router.put("/messages/{message_id}/pin", response_model=MessageOut)
async def toggle_pin(
    message_id: str,
    pinned: bool = True,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> MessageOut:
    ctx = await _load_message(db, message_id, user)
    ctx.require("MANAGE_MESSAGES")
    ctx.message.pinned = pinned
    await db.commit()
    out = (await serialize(db, [ctx.message], user.id))[0]
    await bus.to_server(
        ctx.channel.server_id,
        Event.MESSAGE_UPDATE,
        {"message": out.model_dump(), "channel_id": ctx.channel.id},
    )
    return out


@router.get("/channels/{channel_id}/pins")
async def list_pins(
    channel_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> list[dict]:
    channel = await db.get(Channel, channel_id)
    if channel is None:
        raise not_found("频道")
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("频道")
    rows = (
        await db.scalars(
            select(Message)
            .where(
                Message.channel_id == channel_id,
                Message.pinned.is_(True),
                Message.deleted_at.is_(None),
            )
            .order_by(Message.id.desc())
        )
    ).all()
    return [m.model_dump() for m in await serialize(db, list(rows), user.id)]


@router.post("/messages/{message_id}/reactions", status_code=status.HTTP_204_NO_CONTENT)
async def add_reaction(
    message_id: str,
    body: ReactionIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    ctx = await _load_message(db, message_id, user)
    if reason := _timeout_error(ctx.member):
        raise ApiError(403, ErrorCode.FORBIDDEN, reason, "timeout")
    existing = await db.get(Reaction, (message_id, user.id, body.emoji))
    if existing is None:
        db.add(Reaction(message_id=message_id, user_id=user.id, emoji=body.emoji))
        await db.commit()
        await bus.to_server(
            ctx.channel.server_id,
            Event.MESSAGE_REACTION_ADD,
            {"message_id": message_id, "emoji": body.emoji, "user_id": user.id},
        )


@router.delete("/messages/{message_id}/reactions/{emoji}", status_code=status.HTTP_204_NO_CONTENT)
async def remove_reaction(
    message_id: str,
    emoji: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    ctx = await _load_message(db, message_id, user)
    existing = await db.get(Reaction, (message_id, user.id, emoji))
    if existing is not None:
        await db.delete(existing)
        await db.commit()
        await bus.to_server(
            ctx.channel.server_id,
            Event.MESSAGE_REACTION_REMOVE,
            {"message_id": message_id, "emoji": emoji, "user_id": user.id},
        )


def _copy_blob(storage_key: str) -> str | None:
    """复制对象存储中的文件到新 key；源文件缺失时返回 None。"""
    data = storage.read(storage_key)
    if data is None:
        return None
    suffix = Path(storage_key).suffix[:16]
    key = f"forward/{new_id()}{suffix}"
    storage.save(key, data)
    return key


async def _copy_forward_attachments(
    db: AsyncSession, source_id: str, target_id: str, owner_id: str
) -> int:
    """把来源消息的附件复制到转发消息，返回成功复制的数量。"""
    rows = (
        await db.scalars(select(Attachment).where(Attachment.message_id == source_id))
    ).all()
    copied = 0
    for row in rows:
        key = await asyncio.to_thread(_copy_blob, row.storage_key)
        if key is None:
            continue
        thumb = None
        if row.thumb_storage_key:
            thumb = await asyncio.to_thread(_copy_blob, row.thumb_storage_key)
        db.add(
            Attachment(
                id=new_id(),
                owner_id=owner_id,
                message_id=target_id,
                filename=row.filename,
                mime=row.mime,
                size=row.size,
                storage_key=key,
                thumb_storage_key=thumb,
                uploaded=True,
            )
        )
        copied += 1
    return copied


async def _copy_forward_poll(
    db: AsyncSession, source_id: str, target_id: str, created_by: str
) -> str | None:
    """深拷贝投票（题目/选项/多选/结束状态），不复制任何选票。"""
    poll = await db.scalar(select(Poll).where(Poll.message_id == source_id))
    if poll is None:
        return None
    options = (
        await db.scalars(
            select(PollOption)
            .where(PollOption.poll_id == poll.id)
            .order_by(PollOption.position)
        )
    ).all()
    if not options:
        return None
    copy = Poll(
        message_id=target_id,
        question=poll.question,
        multi=poll.multi,
        closed=poll.closed,
        created_by=created_by,
    )
    db.add(copy)
    await db.flush()
    for option in options:
        db.add(PollOption(poll_id=copy.id, label=option.label, position=option.position))
    await db.flush()
    return copy.id


async def _apply_link_preview(message_id: str) -> None:
    """消息提交后异步抓取链接预览，成功后用 MESSAGE_UPDATE 推送。"""
    try:
        async with SessionLocal() as db:
            message = await db.get(Message, message_id)
            if message is None or message.deleted_at is not None or not message.content:
                return
            payload = dict(message.payload or {})
            if payload.get("embeds"):
                return
            url = link_preview.first_url(message.content)
            if url is None:
                return
            embed = await link_preview.fetch(db, url)
            if embed is None:
                return
            payload["embeds"] = [embed]
            message.payload = payload
            message.version += 1
            await db.commit()
            channel = await db.get(Channel, message.channel_id)
            if channel is None:
                return
            out = (await serialize(db, [message], message.author_id))[0]
            data = out.model_dump()
            data["server_id"] = channel.server_id
            await bus.to_server(
                channel.server_id,
                Event.MESSAGE_UPDATE,
                {"message": data, "channel_id": channel.id},
            )
    except Exception as error:  # pragma: no cover - 外部站点不可控
        log.info("link preview failed for %s: %s", message_id, error)


def _forwarded_type(msg_type: str | None) -> str:
    """转发后消息类型：语音保留 voice，其余使用通用 forward。"""
    return "voice" if msg_type == "voice" else "forward"


def _forwarded_media_payload(msg_type: str | None, source_payload: dict) -> dict:
    """复制转发时仍应保留的 payload 字段（贴纸 / GIF / 语音元数据）。"""
    payload: dict = {}
    for key in ("sticker", "gif"):
        if key in source_payload:
            payload[key] = source_payload[key]
    if msg_type == "voice":
        for key in ("duration_ms", "waveform"):
            if key in source_payload:
                payload[key] = source_payload[key]
    return payload


@router.post("/messages/{message_id}/forward", status_code=201)
async def forward_message(
    message_id: str,
    body: dict,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    target_id = body.get("target_channel_id") or body.get("target_dm_id")
    if not target_id:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "缺少目标会话", "target_channel_id")

    # 来源既可以是频道消息，也可以是私信消息。
    channel_message = await db.get(Message, message_id)
    dm_message = None
    if channel_message is None:
        dm_message = await db.get(DmMessage, message_id)
        if dm_message is None:
            raise not_found("消息")
        source_dm = await db.get(DmChannel, dm_message.dm_id)
        if source_dm is None or user.id not in (source_dm.user_a, source_dm.user_b):
            raise not_found("消息")
        partner = await db.get(User, dm_service.partner_id(source_dm, user.id))
        partner_name = partner.display_name if partner else "私信"
        origin = {
            "label": f"@{partner_name}",
            "is_dm": True,
            "server": None,
            "channel": partner_name,
        }
        content = dm_message.content
    else:
        ctx = await _load_message(db, channel_message.id, user)
        server = await db.get(Server, ctx.channel.server_id)
        origin = {
            "label": f"#{ctx.channel.name}",
            "is_dm": False,
            "server": server.name if server else "",
            "channel": ctx.channel.name,
        }
        content = channel_message.content

    target_channel = await db.get(Channel, target_id)
    dm = None if target_channel else await db.get(DmChannel, target_id)
    if target_channel is None and dm is None:
        raise not_found("目标会话")

    if target_channel is not None:
        perms = await effective_permissions(db, target_channel.server_id, user.id, target_channel.id)
        if "SEND_MESSAGES" not in perms:
            raise forbidden("SEND_MESSAGES")
        forwarded_id = new_id()
        source_msg_type = (
            channel_message.msg_type if channel_message is not None else dm_message.msg_type
        )
        payload: dict = {"forward_from": origin}
        # 贴纸 / GIF / 语音元数据放在 payload 里，转发时按原样保留；投票与附件单独深拷贝。
        source_payload = (
            channel_message.payload if channel_message is not None else dm_message.payload
        ) or {}
        payload.update(_forwarded_media_payload(source_msg_type, source_payload))
        forwarded = Message(
            id=forwarded_id,
            channel_id=target_channel.id,
            author_id=user.id,
            content=content,
            msg_type=_forwarded_type(source_msg_type),
            payload=payload,
        )
        db.add(forwarded)
        source_id = channel_message.id if channel_message is not None else dm_message.id
        copied = await _copy_forward_attachments(db, source_id, forwarded_id, user.id)
        poll_id = (
            await _copy_forward_poll(db, channel_message.id, forwarded_id, user.id)
            if channel_message is not None
            else None
        )
        if poll_id is not None:
            payload["poll_id"] = poll_id
        if copied:
            payload["forward_attachment_count"] = copied
        await db.commit()
        out = (await serialize(db, [forwarded], user.id))[0]
        data = out.model_dump()
        data["server_id"] = target_channel.server_id
        await bus.to_server(target_channel.server_id, Event.MESSAGE_CREATE, data)
        return data

    # 私信目标：校验成员关系/屏蔽，写入私信表并给双方推送。
    if user.id not in (dm.user_a, dm.user_b):
        raise not_found("目标会话")
    partner_id = dm_service.partner_id(dm, user.id)
    if await social.blocked(db, user.id, partner_id):
        raise forbidden("DIRECT_MESSAGE")
    dm_payload: dict = {"forward_from": origin}
    source_msg_type = channel_message.msg_type if channel_message else dm_message.msg_type
    source_payload = (channel_message.payload if channel_message else dm_message.payload) or {}
    dm_payload.update(_forwarded_media_payload(source_msg_type, source_payload))
    forwarded_dm = DmMessage(
        id=new_id(),
        dm_id=dm.id,
        author_id=user.id,
        content=content,
        msg_type=_forwarded_type(source_msg_type),
        payload=dm_payload,
    )
    db.add(forwarded_dm)
    dm.last_message_id = forwarded_dm.id
    dm_service.set_last_read(dm, user.id, forwarded_dm.id)
    source_id = channel_message.id if channel_message is not None else dm_message.id
    copied = await _copy_forward_attachments(db, source_id, forwarded_dm.id, user.id)
    if copied:
        dm_payload["forward_attachment_count"] = copied
    outbox.queue(
        db,
        "user",
        user.id,
        Event.DM_READ,
        {"dm_id": dm.id, "last_read_message_id": forwarded_dm.id},
    )
    await db.flush()
    payload = await dm_service.message_out(db, forwarded_dm)
    await notifications.dm_message(db, forwarded_dm, dm, user)
    outbox.queue(db, "user", dm.user_a, Event.MESSAGE_CREATE, payload)
    outbox.queue(db, "user", dm.user_b, Event.MESSAGE_CREATE, payload)
    await db.commit()
    return payload


@router.get("/channels/{channel_id}/read-states")
async def read_states(
    channel_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> list[dict]:
    channel = await db.get(Channel, channel_id)
    if channel is None:
        raise not_found("频道")
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("频道")
    rows = (await db.scalars(select(ReadState).where(ReadState.channel_id == channel_id))).all()
    users = {
        user.id: user
        for user in (
            await db.scalars(select(User).where(User.id.in_([r.user_id for r in rows] or [""])))
        ).all()
    }
    return [
        {
            "user_id": r.user_id,
            "name": users[r.user_id].display_name if r.user_id in users else "已注销用户",
            "color": users[r.user_id].avatar_color if r.user_id in users else 0x99AAB5,
            "last_read_message_id": r.last_read_message_id,
            "updated_at": r.updated_at.isoformat(),
        }
        for r in rows
    ]


@router.post("/channels/{channel_id}/typing", status_code=status.HTTP_202_ACCEPTED)
async def typing(channel_id: str, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)) -> dict:
    channel = await db.get(Channel, channel_id)
    if channel is None:
        raise not_found("频道")
    perms = await effective_permissions(db, channel.server_id, user.id, channel.id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("频道")
    await bus.to_server(
        channel.server_id,
        Event.TYPING_START,
        {"channel_id": channel_id, "user_id": user.id, "name": user.display_name},
    )
    return {"ok": True}

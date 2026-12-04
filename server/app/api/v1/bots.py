"""机器人与集成：Bot 账号、Webhook、斜杠命令。

- Bot 账号是 users 表里 is_bot=True 的用户，加入服务器后走与真人相同的
  消息 / 成员接口；鉴权用 `Authorization: Bot <token>`。
- Webhook 采用 Discord 风格 URL token：`POST /webhooks/{id}/{token}`，
  外部系统无需登录即可向绑定频道投递消息；撤销后立即 404。
- 斜杠命令：内置 help / shrug 处理器 + 服务器自定义静态模板；
  注册需要 MANAGE_SERVER，执行需要频道 SEND_MESSAGES。
"""

import hashlib
import secrets
from datetime import UTC, datetime, time, timedelta
from typing import Annotated

from fastapi import APIRouter, Depends, Query, status
from pydantic import BaseModel, Field
from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db, utcnow
from app.deps import (
    ChannelContext,
    ServerContext,
    channel_context,
    current_user,
    platform_admin,
    server_context,
)
from app.errors import bad_request, conflict, forbidden, not_found
from app.ids import new_id, new_tag
from app.models import (
    BotApplication,
    BotAppRating,
    BotAppReview,
    BotToken,
    Channel,
    CommandUsage,
    MemberRole,
    Message,
    Role,
    Server,
    ServerMember,
    SlashCommand,
    User,
    Webhook,
)
from app.realtime.bus import bus
from app.realtime.events import Event
from app.realtime.hub import hub
from app.schemas.message import MessageOut
from app.services import notifications, ratelimit

router = APIRouter(tags=["integrations"])


def _digest(token: str) -> str:
    return hashlib.sha256(token.encode()).hexdigest()


class BotCreateIn(BaseModel):
    name: str = Field(min_length=2, max_length=32)


APP_CATEGORIES = ("game", "music", "moderation", "utility", "fun", "other")
APP_SCOPES = ("bot", "applications.commands")
APP_PERMISSIONS = (
    "VIEW_CHANNEL",
    "SEND_MESSAGES",
    "READ_MESSAGE_HISTORY",
    "EMBED_LINKS",
    "ATTACH_FILES",
    "ADD_REACTIONS",
    "MANAGE_MESSAGES",
    "MANAGE_SERVER",
    "CONNECT",
    "SPEAK",
    "USE_APPLICATION_COMMANDS",
)


class BotAppCreateIn(BaseModel):
    name: str = Field(min_length=2, max_length=48)
    description: str = Field(default="", max_length=400)
    icon_color: int = Field(default=0x5865F2, ge=0, le=0xFFFFFF)
    category: str = Field(default="other", pattern=r"^(game|music|moderation|utility|fun|other)$")
    website_url: str = Field(default="", max_length=200)
    scopes: list[str] = Field(default_factory=lambda: ["bot"], max_length=2)
    permissions: list[str] = Field(default_factory=list, max_length=12)


class BotAppPatchIn(BaseModel):
    name: str | None = Field(default=None, min_length=2, max_length=48)
    description: str | None = Field(default=None, max_length=400)
    category: str | None = Field(
        default=None, pattern=r"^(game|music|moderation|utility|fun|other)$"
    )
    website_url: str | None = Field(default=None, max_length=200)
    scopes: list[str] | None = Field(default=None, max_length=2)
    permissions: list[str] | None = Field(default=None, max_length=12)
    published: bool | None = None


class BotAppRatingIn(BaseModel):
    rating: int = Field(ge=1, le=5)
    comment: str = Field(default="", max_length=300)


class BotAppInstallIn(BaseModel):
    permissions: list[str] | None = Field(default=None, max_length=12)


class BotAppReviewIn(BaseModel):
    decision: str = Field(pattern=r"^(approve|reject)$")
    note: str = Field(default="", max_length=300)


class WebhookCreateIn(BaseModel):
    name: str = Field(min_length=1, max_length=80)
    channel_id: str = Field(min_length=1, max_length=24)


class WebhookPostIn(BaseModel):
    content: str = Field(min_length=1, max_length=4000)
    username: str | None = Field(default=None, max_length=32)


class CommandCreateIn(BaseModel):
    name: str = Field(min_length=1, max_length=32, pattern=r"^[a-z0-9-]+$")
    description: str = Field(default="", max_length=200)
    kind: str = Field(default="custom", pattern="^(builtin|custom)$")
    response: str = Field(default="", max_length=500)


class CommandRunIn(BaseModel):
    args: str = Field(default="", max_length=500)


BUILTIN_COMMANDS: dict[str, str] = {
    "help": "列出本服务器可用的斜杠命令",
    "shrug": "在消息末尾追加 ¯\\_(ツ)_/¯",
}


def _iso(value) -> str | None:  # noqa: ANN001
    return value.isoformat().replace("+00:00", "Z") if value else None


def _record_usage(db: AsyncSession, ctx: ChannelContext, command_id: str | None, name: str) -> None:
    db.add(
        CommandUsage(
            id=new_id(),
            server_id=ctx.server.id,
            command_id=command_id,
            command_name=name,
            user_id=ctx.user.id,
            channel_id=ctx.channel.id,
        )
    )


async def _create_bot_user(db: AsyncSession, name: str) -> User:
    user_id = new_id()
    for _ in range(10):
        tag = new_tag()
        if await db.scalar(select(User.id).where(User.username == name, User.tag == tag)) is None:
            break
    else:  # pragma: no cover - 极端冲突
        raise conflict("机器人名称太热门，请换一个", "name")
    user = User(
        id=user_id,
        username=name,
        tag=tag,
        email=f"bot-{user_id}@bots.local",
        password_hash="!",
        display_name=name[:32],
        about="",
        is_bot=True,
    )
    db.add(user)
    await db.flush()
    return user


async def _add_member_everyone(db: AsyncSession, server_id: str, user_id: str) -> None:
    if await db.get(ServerMember, (server_id, user_id)) is None:
        db.add(ServerMember(server_id=server_id, user_id=user_id))
    everyone = await db.scalar(
        select(Role).where(Role.server_id == server_id, Role.is_everyone.is_(True))
    )
    if everyone is not None and await db.get(MemberRole, (server_id, user_id, everyone.id)) is None:
        db.add(MemberRole(server_id=server_id, user_id=user_id, role_id=everyone.id))


# ---------------------------------------------------------------------------
# Bot 账号
# ---------------------------------------------------------------------------


@router.post("/servers/{server_id}/bots", status_code=status.HTTP_201_CREATED)
async def create_bot(
    body: BotCreateIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    user = await _create_bot_user(db, body.name)
    await _add_member_everyone(db, ctx.server.id, user.id)
    token = secrets.token_hex(32)
    db.add(
        BotToken(
            id=new_id(),
            bot_user_id=user.id,
            server_id=ctx.server.id,
            token_hash=_digest(token),
        )
    )
    await db.commit()
    # token 只在创建时返回一次
    return {"id": user.id, "name": user.display_name, "tag": user.tag, "token": token}


@router.get("/servers/{server_id}/bots")
async def list_bots(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    tokens = (
        await db.scalars(
            select(BotToken).where(BotToken.server_id == ctx.server.id, BotToken.revoked.is_(False))
        )
    ).all()
    users = {
        u.id: u
        for u in (
            await db.scalars(select(User).where(User.id.in_([t.bot_user_id for t in tokens] or [""])))
        ).all()
    }
    bot_ids = [token.bot_user_id for token in tokens] or [""]
    stats: dict[str, tuple[int, str | None, str, str]] = {}
    grouped = (
        await db.execute(
            select(
                Message.author_id,
                func.count(Message.id),
                func.max(Message.created_at),
                func.max(Message.id),
            )
            .join(Channel, Channel.id == Message.channel_id)
            .where(
                Channel.server_id == ctx.server.id,
                Message.author_id.in_(bot_ids),
                Message.deleted_at.is_(None),
            )
            .group_by(Message.author_id)
        )
    ).all()
    latest_ids = [item[3] for item in grouped if item[3]]
    previews: dict[str, str] = {}
    if latest_ids:
        for message in (
            await db.scalars(select(Message).where(Message.id.in_(latest_ids)))
        ).all():
            previews[message.id] = " ".join(message.content.split())[:80]
    for author_id, count, last, last_id in grouped:
        stats[author_id] = (
            int(count or 0),
            last.isoformat().replace("+00:00", "Z") if last else None,
            previews.get(last_id or "", ""),
            last_id or "",
        )
    return [
        {
            "id": token.bot_user_id,
            "name": users[token.bot_user_id].display_name if token.bot_user_id in users else "已注销",
            "tag": users[token.bot_user_id].tag if token.bot_user_id in users else "",
            "created_at": token.created_at.isoformat(),
            "message_count": stats.get(token.bot_user_id, (0, None, "", ""))[0],
            "last_active_at": stats.get(token.bot_user_id, (0, None, "", ""))[1],
            "last_active_preview": stats.get(token.bot_user_id, (0, None, "", ""))[2],
        }
        for token in tokens
    ]


@router.delete("/servers/{server_id}/bots/{bot_user_id}", status_code=status.HTTP_204_NO_CONTENT)
async def revoke_bot(
    bot_user_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    tokens = (await db.scalars(select(BotToken).where(BotToken.bot_user_id == bot_user_id))).all()
    if not any(token.server_id == ctx.server.id for token in tokens):
        raise not_found("机器人")
    for token in tokens:
        token.revoked = True
        hub.close_token(token.id)
    await db.commit()


# ---------------------------------------------------------------------------
# Webhook
# ---------------------------------------------------------------------------


@router.post("/servers/{server_id}/webhooks", status_code=status.HTTP_201_CREATED)
async def create_webhook(
    body: WebhookCreateIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    channel = await db.get(Channel, body.channel_id)
    if channel is None or channel.server_id != ctx.server.id:
        raise not_found("频道")
    bot_user = await _create_bot_user(db, f"Webhook · {body.name}")
    token = secrets.token_hex(24)
    webhook = Webhook(
        id=new_id(),
        server_id=ctx.server.id,
        channel_id=channel.id,
        bot_user_id=bot_user.id,
        name=body.name,
        token_hash=_digest(token),
    )
    db.add(webhook)
    await db.commit()
    return {
        "id": webhook.id,
        "name": webhook.name,
        "channel_id": channel.id,
        "url": f"{settings.app_base_url.rstrip('/')}/api/v1/webhooks/{webhook.id}/{token}",
        "token": token,
    }


@router.get("/servers/{server_id}/webhooks")
async def list_webhooks(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    rows = (
        await db.scalars(select(Webhook).where(Webhook.server_id == ctx.server.id, Webhook.revoked.is_(False)))
    ).all()
    stats: dict[str, tuple[int, str | None, str]] = {}
    recent: dict[str, list[dict]] = {}
    if rows:
        hook_expr = Message.payload["webhook_id"].as_string()
        hook_ids = [row.id for row in rows]
        grouped = (
            await db.execute(
                select(
                    hook_expr,
                    func.count(Message.id),
                    func.max(Message.created_at),
                    func.max(Message.id),
                )
                .where(
                    Message.deleted_at.is_(None),
                    hook_expr.in_(hook_ids),
                )
                .group_by(hook_expr)
            )
        ).all()
        latest_ids = [item[3] for item in grouped if item[3]]
        previews: dict[str, str] = {}
        if latest_ids:
            latest_rows = (
                await db.scalars(select(Message).where(Message.id.in_(latest_ids)))
            ).all()
            for message in latest_rows:
                preview = " ".join(message.content.split())[:80]
                previews[message.id] = preview
        for hook_id, count, last, last_id in grouped:
            if hook_id:
                stats[hook_id] = (
                    int(count or 0),
                    last.isoformat().replace("+00:00", "Z") if last else None,
                    previews.get(last_id or "", ""),
                )

        ranked = (
            select(
                hook_expr.label("hook"),
                Message.id.label("id"),
                Message.content.label("content"),
                Message.created_at.label("created_at"),
                func.row_number()
                .over(partition_by=hook_expr, order_by=Message.id.desc())
                .label("rn"),
            )
            .where(Message.deleted_at.is_(None), hook_expr.in_(hook_ids))
            .subquery()
        )
        recent_rows = (
            await db.execute(select(ranked).where(ranked.c.rn <= 5))
        ).all()
        for item in sorted(recent_rows, key=lambda row: (row.hook, row.rn)):
            if not item.hook:
                continue
            recent.setdefault(item.hook, []).append(
                {
                    "id": item.id,
                    "content": " ".join(item.content.split())[:80],
                    "created_at": item.created_at.isoformat().replace("+00:00", "Z"),
                }
            )
    return [
        {
            "id": row.id,
            "name": row.name,
            "channel_id": row.channel_id,
            "created_at": row.created_at.isoformat(),
            "delivery_count": stats.get(row.id, (0, None, ""))[0],
            "last_delivery_at": stats.get(row.id, (0, None, ""))[1],
            "last_delivery_preview": stats.get(row.id, (0, None, ""))[2],
            "recent_deliveries": recent.get(row.id, []),
        }
        for row in rows
    ]


@router.post("/servers/{server_id}/webhooks/{webhook_id}/test", status_code=status.HTTP_201_CREATED)
async def test_webhook(
    webhook_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """管理页「测试」按钮：用该 Webhook 的身份向绑定频道发一条示例消息。"""
    ctx.require("MANAGE_SERVER")
    webhook = await db.get(Webhook, webhook_id)
    if webhook is None or webhook.server_id != ctx.server.id or webhook.revoked:
        raise not_found("Webhook")
    channel = await db.get(Channel, webhook.channel_id)
    if channel is None:
        raise not_found("频道")
    bot_user = await db.get(User, webhook.bot_user_id)
    if bot_user is None:  # pragma: no cover - 级联删除保护
        raise not_found("Webhook")
    ratelimit.check(
        f"webhook:{webhook.id}",
        settings.rate_limit_messages,
        settings.rate_limit_window_seconds,
    )
    message = Message(
        id=new_id(),
        channel_id=channel.id,
        author_id=bot_user.id,
        content="这是一条 Webhook 测试消息：配置成功 ✅",
        msg_type="text",
        payload={"webhook_id": webhook.id, "webhook_name": webhook.name},
    )
    db.add(message)
    await db.commit()
    data = (await _serialize_channel_message(db, message, viewer_id=ctx.user.id)).model_dump()
    data["server_id"] = channel.server_id
    await bus.to_server(channel.server_id, Event.MESSAGE_CREATE, data)
    return data


@router.delete("/servers/{server_id}/webhooks/{webhook_id}", status_code=status.HTTP_204_NO_CONTENT)
async def revoke_webhook(
    webhook_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    webhook = await db.get(Webhook, webhook_id)
    if webhook is None or webhook.server_id != ctx.server.id or webhook.revoked:
        raise not_found("Webhook")
    webhook.revoked = True
    await db.commit()


async def _webhook_by_token(db: AsyncSession, webhook_id: str, token: str) -> Webhook:
    webhook = await db.get(Webhook, webhook_id)
    if webhook is None or webhook.revoked or webhook.token_hash != _digest(token):
        # 不区分「不存在」与「令牌错误」，避免探测
        raise not_found("Webhook")
    return webhook


@router.get("/webhooks/{webhook_id}/{token}")
async def webhook_info(webhook_id: str, token: str, db: AsyncSession = Depends(get_db)) -> dict:
    webhook = await _webhook_by_token(db, webhook_id, token)
    return {"id": webhook.id, "name": webhook.name, "channel_id": webhook.channel_id}


@router.post("/webhooks/{webhook_id}/{token}", status_code=status.HTTP_201_CREATED)
async def webhook_post(
    webhook_id: str,
    token: str,
    body: WebhookPostIn,
    db: AsyncSession = Depends(get_db),
) -> dict:
    webhook = await _webhook_by_token(db, webhook_id, token)
    ratelimit.check(f"webhook:{webhook.id}", settings.rate_limit_messages, settings.rate_limit_window_seconds)
    channel = await db.get(Channel, webhook.channel_id)
    if channel is None:
        raise not_found("频道")
    bot_user = await db.get(User, webhook.bot_user_id)
    if bot_user is None:  # pragma: no cover - 级联删除保护
        raise not_found("Webhook")

    message = Message(
        id=new_id(),
        channel_id=channel.id,
        author_id=bot_user.id,
        content=body.content,
        msg_type="text",
        payload={"webhook_id": webhook.id, "webhook_name": body.username or webhook.name},
    )
    db.add(message)
    await db.commit()

    data = (
        await _serialize_channel_message(db, message, viewer_id=bot_user.id)
    ).model_dump()
    data["server_id"] = channel.server_id
    await bus.to_server(channel.server_id, Event.MESSAGE_CREATE, data)
    return data


async def _serialize_channel_message(
    db: AsyncSession, message: Message, viewer_id: str
) -> MessageOut:
    """复用消息序列化，避免 webhooks 依赖用户态查询。"""
    from app.api.v1.messages import serialize

    out = (await serialize(db, [message], viewer_id))[0]
    return out


# ---------------------------------------------------------------------------
# 斜杠命令
# ---------------------------------------------------------------------------


@router.post("/servers/{server_id}/commands", status_code=status.HTTP_201_CREATED)
async def create_command(
    body: CommandCreateIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    if body.kind == "builtin" and body.name not in BUILTIN_COMMANDS:
        raise bad_request(f"内置命令只有：{', '.join(BUILTIN_COMMANDS)}", "name")
    if body.kind == "custom" and not body.response.strip():
        raise bad_request("自定义命令需要填写 response 模板", "response")
    existing = await db.scalar(
        select(SlashCommand).where(SlashCommand.server_id == ctx.server.id, SlashCommand.name == body.name)
    )
    if existing is not None:
        raise conflict("同名命令已存在", "name")
    command = SlashCommand(
        id=new_id(),
        server_id=ctx.server.id,
        name=body.name,
        description=body.description,
        kind=body.kind,
        response=body.response,
        created_by=ctx.user.id,
    )
    db.add(command)
    await db.commit()
    return {
        "id": command.id,
        "name": command.name,
        "description": command.description,
        "kind": command.kind,
    }


@router.get("/servers/{server_id}/commands")
async def list_commands(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
    range_days: Annotated[int, Query(ge=0, le=3650)] = 0,
) -> list[dict]:
    rows = (
        await db.scalars(
            select(SlashCommand).where(SlashCommand.server_id == ctx.server.id).order_by(SlashCommand.name)
        )
    ).all()
    usage_users: dict[str, list[dict]] = {}
    usage_channels: dict[str, list[dict]] = {}
    totals: dict[str, list] = {}
    usage_filters = [CommandUsage.server_id == ctx.server.id]
    if range_days:
        usage_filters.append(
            CommandUsage.created_at >= utcnow() - timedelta(days=range_days)
        )
    user_rows = (
        await db.execute(
            select(
                CommandUsage.command_name,
                CommandUsage.user_id,
                func.count(CommandUsage.id),
                func.max(CommandUsage.created_at),
            )
            .where(*usage_filters)
            .group_by(CommandUsage.command_name, CommandUsage.user_id)
        )
    ).all()
    channel_rows = (
        await db.execute(
            select(
                CommandUsage.command_name,
                CommandUsage.channel_id,
                func.count(CommandUsage.id),
                func.max(CommandUsage.created_at),
            )
            .where(*usage_filters)
            .group_by(CommandUsage.command_name, CommandUsage.channel_id)
        )
    ).all()
    user_ids = {row[1] for row in user_rows}
    channel_ids = {row[1] for row in channel_rows}

    trend_days = range_days or 14
    today = utcnow().date()
    dates = [today - timedelta(days=trend_days - 1 - index) for index in range(trend_days)]
    start_at = datetime.combine(dates[0], time.min, tzinfo=UTC)
    trend_rows = (
        await db.execute(
            select(
                CommandUsage.command_name,
                func.date(CommandUsage.created_at),
                func.count(CommandUsage.id),
            )
            .where(
                CommandUsage.server_id == ctx.server.id,
                CommandUsage.created_at >= start_at,
            )
            .group_by(CommandUsage.command_name, func.date(CommandUsage.created_at))
        )
    ).all()
    trend_counts: dict[str, dict[str, int]] = {}
    for name, day, count in trend_rows:
        key = str(day)[:10]
        trend_counts.setdefault(name, {})[key] = int(count or 0)

    def trend_for(name: str) -> list[dict]:
        bucket = trend_counts.get(name, {})
        return [
            {"date": item.isoformat(), "count": bucket.get(item.isoformat(), 0)}
            for item in dates
        ]
    user_names = {
        user.id: user.display_name
        for user in (
            await db.scalars(select(User).where(User.id.in_(user_ids or [""])))
        ).all()
    }
    channel_names = {
        channel.id: channel.name
        for channel in (
            await db.scalars(select(Channel).where(Channel.id.in_(channel_ids or [""])))
        ).all()
    }
    for name, user_id, count, last in user_rows:
        usage_users.setdefault(name, []).append(
            {
                "name": user_names.get(user_id, "未知用户"),
                "count": int(count or 0),
                "last_used_at": _iso(last),
            }
        )
        total = totals.setdefault(name, [0, None])
        total[0] += int(count or 0)
        if last and (total[1] is None or last > total[1]):
            total[1] = last
    for name, channel_id, count, last in channel_rows:
        usage_channels.setdefault(name, []).append(
            {
                "name": channel_names.get(channel_id, "未知频道"),
                "count": int(count or 0),
                "last_used_at": _iso(last),
            }
        )
        total = totals.setdefault(name, [0, None])
        if total[0] == 0:
            total[0] = int(count or 0)
        if last and (total[1] is None or last > total[1]):
            total[1] = last
    for items in list(usage_users.values()) + list(usage_channels.values()):
        items.sort(key=lambda item: (item["count"], item["last_used_at"] or ""), reverse=True)
        del items[3:]

    out = []
    for row in rows:
        total = totals.get(row.name)
        if range_days:
            use_count = total[0] if total else 0
            last_used = total[1] if total else None
        else:
            use_count = row.use_count
            last_used = row.last_used_at
            if total and total[1] and (last_used is None or total[1] > last_used):
                last_used = total[1]
        out.append(
            {
                "id": row.id,
                "name": row.name,
                "description": row.description,
                "kind": row.kind,
                "response": row.response,
                "use_count": use_count,
                "last_used_at": _iso(last_used),
                "usage_users": usage_users.get(row.name, []),
                "usage_channels": usage_channels.get(row.name, []),
                "usage_trend": trend_for(row.name),
                "trend_days": trend_days,
            }
        )
    # 内置命令对所有服务器可见
    out += [
        {
            "id": f"builtin:{name}",
            "name": name,
            "description": description,
            "kind": "builtin",
            "response": "",
            "use_count": totals.get(name, [0, None])[0],
            "last_used_at": _iso(totals[name][1]) if name in totals else None,
            "usage_users": usage_users.get(name, []),
            "usage_channels": usage_channels.get(name, []),
            "usage_trend": trend_for(name),
            "trend_days": trend_days,
        }
        for name, description in BUILTIN_COMMANDS.items()
        if not any(item["name"] == name for item in out)
    ]
    return out


@router.delete("/servers/{server_id}/commands/{command_id}", status_code=status.HTTP_204_NO_CONTENT)
async def delete_command(
    command_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    command = await db.get(SlashCommand, command_id)
    if command is None or command.server_id != ctx.server.id:
        raise not_found("命令")
    await db.delete(command)
    await db.commit()


@router.post("/channels/{channel_id}/commands/{name}")
async def run_command(
    channel_id: str,
    name: str,
    body: CommandRunIn,
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("SEND_MESSAGES")
    ratelimit.check(f"msg:{ctx.user.id}", settings.rate_limit_messages, settings.rate_limit_window_seconds)

    command = await db.scalar(
        select(SlashCommand).where(
            SlashCommand.server_id == ctx.server.id, SlashCommand.name == name.lstrip("/")
        )
    )
    builtin = name.lstrip("/") in BUILTIN_COMMANDS

    if command is None and not builtin:
        raise not_found("命令")

    # 自定义 / 带 builtin 行的命令记录调用次数；纯内置 help/shrug 没有行可记。
    if command is not None:
        command.use_count = (command.use_count or 0) + 1
        command.last_used_at = utcnow()

    if builtin or (command is not None and command.kind == "builtin"):
        key = name.lstrip("/")
        if key == "help":
            items = await list_commands(ctx=ServerContext(
                server=ctx.server,
                member=ctx.member,
                perms=ctx.perms,
                user=ctx.user,
            ), db=db)
            listing = "\n".join(f"/{item['name']} — {item['description']}" for item in items)
            _record_usage(db, ctx, command.id if command is not None else None, "help")
            await db.commit()
            return {"type": "command", "name": "help", "response": listing or "暂无可用命令", "ephemeral": True}
        if key == "shrug":
            content = (body.args + " " if body.args.strip() else "") + "¯\\_(ツ)_/¯"
            message = Message(
                id=new_id(),
                channel_id=ctx.channel.id,
                author_id=ctx.user.id,
                content=content,
                msg_type="text",
            )
            db.add(message)
            _record_usage(db, ctx, command.id if command is not None else None, "shrug")
            await db.commit()
            data = (await _serialize_channel_message(db, message, ctx.user.id)).model_dump()
            data["server_id"] = ctx.server.id
            await bus.to_server(ctx.server.id, Event.MESSAGE_CREATE, data)
            return {"type": "command", "name": "shrug", "response": content, "message_id": message.id}

    assert command is not None
    response = command.response.replace("{args}", body.args) if "{args}" in command.response else command.response
    if body.args.strip() and "{args}" not in command.response:
        response = f"{response} {body.args}".strip()
    _record_usage(db, ctx, command.id, command.name)
    await db.commit()
    return {"type": "command", "name": command.name, "response": response, "ephemeral": True}


__all__ = ["BUILTIN_COMMANDS", "router"]


# ---------------------------------------------------------------------------
# 应用目录
# ---------------------------------------------------------------------------


async def _rating_stats(
    db: AsyncSession, app_ids: list[str]
) -> dict[str, tuple[float, int]]:
    if not app_ids:
        return {}
    rows = (
        await db.execute(
            select(
                BotAppRating.app_id,
                func.avg(BotAppRating.rating),
                func.count(),
            )
            .where(BotAppRating.app_id.in_(app_ids))
            .group_by(BotAppRating.app_id)
        )
    ).all()
    return {
        app_id: (round(float(average or 0), 2), int(count)) for app_id, average, count in rows
    }


def _app_out(
    app: BotApplication,
    owner: User | None = None,
    installations: int = 0,
    rating_average: float = 0.0,
    rating_count: int = 0,
) -> dict:
    return {
        "id": app.id,
        "name": app.name,
        "description": app.description,
        "icon_color": app.icon_color,
        "client_id": app.client_id,
        "published": app.published,
        "bot_user_id": app.bot_user_id,
        "owner_name": owner.display_name if owner else "",
        "owner_id": app.owner_id,
        "category": app.category,
        "website_url": app.website_url,
        "scopes": app.scopes or ["bot"],
        "permissions": app.permissions or [],
        "review_status": app.review_status,
        "review_note": app.review_note,
        "submitted_at": _iso(app.submitted_at),
        "reviewed_at": _iso(app.reviewed_at),
        "installations": installations,
        "rating_average": rating_average,
        "rating_count": rating_count,
        "created_at": _iso(app.created_at),
    }


def _clean_access(scopes: list[str], permissions: list[str]) -> tuple[list[str], list[str]]:
    clean_scopes = list(dict.fromkeys(item.strip() for item in scopes if item.strip()))
    clean_perms = list(dict.fromkeys(item.strip() for item in permissions if item.strip()))
    invalid = [item for item in clean_scopes if item not in APP_SCOPES]
    if invalid:
        raise bad_request(f"未知 scope：{invalid[0]}", "scopes")
    invalid = [item for item in clean_perms if item not in APP_PERMISSIONS]
    if invalid:
        raise bad_request(f"未知权限：{invalid[0]}", "permissions")
    if not clean_scopes:
        raise bad_request("至少选择一个 scope", "scopes")
    return clean_scopes, clean_perms


def _validate_listing(app: BotApplication) -> None:
    if len(app.name.strip()) < 2:
        raise bad_request("应用名称至少 2 个字符", "name")
    if len(app.description.strip()) < 20:
        raise bad_request("上架描述至少 20 个字符，方便用户了解用途", "description")
    if app.category not in APP_CATEGORIES:
        raise bad_request("分类不合法", "category")
    if app.website_url and not app.website_url.startswith(("http://", "https://")):
        raise bad_request("官网必须是 http/https", "website_url")


def _submit_app(app: BotApplication) -> None:
    if app.review_status == "pending":
        raise conflict("应用已在审核中")
    _validate_listing(app)
    app.review_status = "pending"
    app.review_note = ""
    app.published = False
    app.submitted_at = utcnow()



async def _app_owner(
    db: AsyncSession, app_id: str, user: User
) -> BotApplication:
    app = await db.get(BotApplication, app_id)
    if app is None or app.owner_id != user.id:
        raise not_found("应用")
    return app


@router.post("/apps", status_code=status.HTTP_201_CREATED)
async def create_app(
    body: BotAppCreateIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    access_scopes, access_permissions = _clean_access(body.scopes, body.permissions)
    bot_user = await _create_bot_user(db, f"{body.name} Bot")
    secret = secrets.token_hex(32)
    app = BotApplication(
        id=new_id(),
        owner_id=user.id,
        bot_user_id=bot_user.id,
        name=body.name.strip(),
        description=body.description.strip(),
        icon_color=body.icon_color,
        category=body.category,
        website_url=body.website_url.strip(),
        scopes=access_scopes,
        permissions=access_permissions,
        review_status="draft",
        client_id=new_id(),
        client_secret_hash=_digest(secret),
        published=False,
    )
    db.add(app)
    await db.commit()
    return {**_app_out(app, user), "client_secret": secret}


@router.get("/apps")
async def list_apps(
    q: str = Query(default="", max_length=64),
    category: str = Query(default=""),
    sort: str = Query(default="popular", pattern="^(popular|new|name)$"),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    apps = (
        await db.scalars(
            select(BotApplication)
            .where(BotApplication.published.is_(True))
            .order_by(BotApplication.name)
        )
    ).all()
    owners = {
        row.id: row
        for row in (
            await db.scalars(
                select(User).where(User.id.in_([app.owner_id for app in apps] or [""]))
            )
        ).all()
    }
    counts: dict[str, int] = {}
    if apps:
        for app_id, count in (
            await db.execute(
                select(BotToken.app_id, func.count())
                .where(
                    BotToken.app_id.in_([app.id for app in apps]),
                    BotToken.revoked.is_(False),
                )
                .group_by(BotToken.app_id)
            )
        ).all():
            counts[app_id] = int(count)
    if category:
        apps = [app for app in apps if app.category == category]
    needle = q.strip().lower()
    if needle:
        apps = [
            app
            for app in apps
            if needle in app.name.lower() or needle in app.description.lower()
        ]
    if sort == "popular":
        apps.sort(key=lambda item: (-counts.get(item.id, 0), item.name.lower()))
    elif sort == "new":
        apps.sort(key=lambda item: item.created_at, reverse=True)
    else:
        apps.sort(key=lambda item: item.name.lower())
    apps = apps[:50]
    ratings = await _rating_stats(db, [app.id for app in apps])
    return [
        _app_out(
            app,
            owners.get(app.owner_id),
            counts.get(app.id, 0),
            ratings.get(app.id, (0.0, 0))[0],
            ratings.get(app.id, (0.0, 0))[1],
        )
        for app in apps
    ]


@router.get("/apps/mine")
async def my_apps(
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    apps = (
        await db.scalars(
            select(BotApplication)
            .where(BotApplication.owner_id == user.id)
            .order_by(BotApplication.created_at.desc())
        )
    ).all()
    counts: dict[str, int] = {}
    if apps:
        for app_id, count in (
            await db.execute(
                select(BotToken.app_id, func.count())
                .where(
                    BotToken.app_id.in_([app.id for app in apps]),
                    BotToken.revoked.is_(False),
                )
                .group_by(BotToken.app_id)
            )
        ).all():
            counts[app_id] = int(count)
    ratings = await _rating_stats(db, [app.id for app in apps])
    return [
        {
            **_app_out(
                app,
                user,
                counts.get(app.id, 0),
                ratings.get(app.id, (0.0, 0))[0],
                ratings.get(app.id, (0.0, 0))[1],
            )
        }
        for app in apps
    ]


@router.patch("/apps/{app_id}")
async def patch_app(
    app_id: str,
    body: BotAppPatchIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _app_owner(db, app_id, user)
    if body.name is not None:
        app.name = body.name.strip()
    if body.description is not None:
        app.description = body.description.strip()
    if body.category is not None:
        app.category = body.category
    if body.website_url is not None:
        app.website_url = body.website_url.strip()
    if body.scopes is not None or body.permissions is not None:
        access_scopes, access_permissions = _clean_access(
            body.scopes if body.scopes is not None else (app.scopes or ["bot"]),
            body.permissions if body.permissions is not None else (app.permissions or []),
        )
        app.scopes = access_scopes
        app.permissions = access_permissions
    if body.published is not None:
        # 兼容旧契约：published=true 表示送审，false 表示下架回草稿
        if body.published:
            _submit_app(app)
        else:
            app.published = False
            app.review_status = "draft"
            app.review_note = ""
    await db.commit()
    return _app_out(app, user)


@router.post("/apps/{app_id}/submit")
async def submit_app(
    app_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _app_owner(db, app_id, user)
    _submit_app(app)
    await db.commit()
    return _app_out(app, user)


@router.post("/apps/{app_id}/withdraw")
async def withdraw_app(
    app_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _app_owner(db, app_id, user)
    app.published = False
    app.review_status = "draft"
    app.review_note = ""
    await db.commit()
    return _app_out(app, user)


@router.get("/admin/bot-apps")
async def admin_list_apps(
    status_filter: str = Query(default="pending", alias="status"),
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    stmt = select(BotApplication)
    if status_filter != "all":
        if status_filter not in {"pending", "approved", "rejected", "draft"}:
            raise bad_request("状态不合法", "status")
        stmt = stmt.where(BotApplication.review_status == status_filter)
    apps = (await db.scalars(stmt.order_by(BotApplication.submitted_at.desc()).limit(100))).all()
    owners = {
        row.id: row
        for row in (
            await db.scalars(
                select(User).where(User.id.in_([app.owner_id for app in apps] or [""]))
            )
        ).all()
    }
    ratings = await _rating_stats(db, [app.id for app in apps])
    return [
        _app_out(
            app,
            owners.get(app.owner_id),
            rating_average=ratings.get(app.id, (0.0, 0))[0],
            rating_count=ratings.get(app.id, (0.0, 0))[1],
        )
        for app in apps
    ]


@router.post("/admin/bot-apps/{app_id}/review")
async def review_app(
    app_id: str,
    body: BotAppReviewIn,
    reviewer: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> dict:
    app = await db.get(BotApplication, app_id)
    if app is None:
        raise not_found("应用")
    if app.review_status != "pending":
        raise conflict("应用不在审核中")
    if body.decision == "reject" and len(body.note.strip()) < 2:
        raise bad_request("拒绝时请填写原因", "note")
    approved = body.decision == "approve"
    app.review_status = "approved" if approved else "rejected"
    app.review_note = body.note.strip()
    app.published = approved
    app.reviewed_at = utcnow()
    app.reviewed_by = reviewer.id
    db.add(
        BotAppReview(
            id=new_id(),
            app_id=app.id,
            reviewer_id=reviewer.id,
            decision=app.review_status,
            note=app.review_note,
        )
    )
    notifications.create(
        db,
        app.owner_id,
        "bot_app_review",
        "bot_app",
        app.id,
        title="应用审核通过" if approved else "应用审核未通过",
        body=(
            f"「{app.name}」已上架应用目录。"
            if approved
            else f"「{app.name}」未通过：{app.review_note}"
        ),
    )
    await db.commit()
    owner = await db.get(User, app.owner_id)
    return _app_out(app, owner)


@router.post("/apps/{app_id}/install/{server_id}")
async def install_app(
    app_id: str,
    server_id: str,
    body: BotAppInstallIn | None = None,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    app = await db.get(BotApplication, app_id)
    if app is None or (not app.published and app.owner_id != ctx.user.id):
        raise not_found("应用")
    declared = app.permissions
    # 旧应用没有权限清单：安装令牌保持 NULL，表示沿用历史的不限制行为
    granted = declared
    if body is not None and body.permissions is not None:
        if declared is None:
            raise bad_request("该应用未声明权限，无法指定安装权限", "permissions")
        requested = list(dict.fromkeys(item.strip() for item in body.permissions if item.strip()))
        invalid = [item for item in requested if item not in declared]
        if invalid:
            raise bad_request(f"应用未声明权限：{invalid[0]}", "permissions")
        granted = requested
    existing = await db.scalar(
        select(BotToken).where(
            BotToken.app_id == app.id,
            BotToken.server_id == server_id,
            BotToken.revoked.is_(False),
        )
    )
    if existing is None:
        await _add_member_everyone(db, server_id, app.bot_user_id)
        db.add(
            BotToken(
                id=new_id(),
                app_id=app.id,
                bot_user_id=app.bot_user_id,
                server_id=server_id,
                token_hash=_digest(secrets.token_hex(32)),
                permissions=granted,
            )
        )
        await db.commit()
    elif body is not None and body.permissions is not None:
        existing.permissions = granted
        await db.commit()
    return {
        "installed": True,
        "app_id": app.id,
        "server_id": server_id,
        "permissions": granted,
    }


async def _visible_app(db: AsyncSession, app_id: str, user: User) -> BotApplication:
    app = await db.get(BotApplication, app_id)
    if app is None or (not app.published and app.owner_id != user.id):
        raise not_found("应用")
    return app


async def _can_rate(db: AsyncSession, app: BotApplication, user: User) -> bool:
    server_ids = list(
        (
            await db.scalars(
                select(BotToken.server_id)
                .where(BotToken.app_id == app.id, BotToken.revoked.is_(False))
                .distinct()
            )
        ).all()
    )
    if not server_ids:
        return False
    member = await db.scalar(
        select(ServerMember.server_id)
        .where(
            ServerMember.user_id == user.id,
            ServerMember.server_id.in_(server_ids),
        )
        .limit(1)
    )
    return member is not None


async def _rating_summary(db: AsyncSession, app_id: str) -> dict:
    rows = (
        await db.execute(
            select(BotAppRating.rating, func.count())
            .where(BotAppRating.app_id == app_id)
            .group_by(BotAppRating.rating)
        )
    ).all()
    distribution = {score: 0 for score in range(1, 6)}
    for score, count in rows:
        distribution[int(score)] = int(count)
    total = sum(distribution.values())
    average = (
        round(sum(score * count for score, count in distribution.items()) / total, 2)
        if total
        else 0.0
    )
    return {
        "average": average,
        "count": total,
        "distribution": [distribution[score] for score in range(1, 6)],
    }


@router.put("/apps/{app_id}/rating")
async def rate_app(
    app_id: str,
    body: BotAppRatingIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _visible_app(db, app_id, user)
    if not await _can_rate(db, app, user):
        raise forbidden("RATE_APP")
    row = await db.scalar(
        select(BotAppRating).where(
            BotAppRating.app_id == app.id, BotAppRating.user_id == user.id
        )
    )
    comment = body.comment.strip()
    if row is None:
        row = BotAppRating(
            id=new_id(),
            app_id=app.id,
            user_id=user.id,
            rating=body.rating,
            comment=comment,
        )
        db.add(row)
    else:
        row.rating = body.rating
        row.comment = comment
    await db.commit()
    summary = await _rating_summary(db, app.id)
    return {"rating": row.rating, "comment": row.comment, **summary}


@router.get("/apps/{app_id}/ratings")
async def list_app_ratings(
    app_id: str,
    limit: int = Query(default=30, ge=1, le=100),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _visible_app(db, app_id, user)
    rows = (
        await db.execute(
            select(BotAppRating, User)
            .join(User, User.id == BotAppRating.user_id)
            .where(BotAppRating.app_id == app.id)
            .order_by(BotAppRating.updated_at.desc())
            .limit(limit)
        )
    ).all()
    summary = await _rating_summary(db, app.id)
    mine = await db.scalar(
        select(BotAppRating).where(
            BotAppRating.app_id == app.id, BotAppRating.user_id == user.id
        )
    )
    return {
        **summary,
        "my_rating": mine.rating if mine else None,
        "my_comment": mine.comment if mine else "",
        "items": [
            {
                "user_id": row.user_id,
                "user_name": author.display_name,
                "avatar_color": author.avatar_color,
                "rating": row.rating,
                "comment": row.comment,
                "updated_at": _iso(row.updated_at),
            }
            for row, author in rows
        ],
    }


@router.delete("/apps/{app_id}/rating", status_code=status.HTTP_204_NO_CONTENT)
async def delete_app_rating(
    app_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    app = await _visible_app(db, app_id, user)
    row = await db.scalar(
        select(BotAppRating).where(
            BotAppRating.app_id == app.id, BotAppRating.user_id == user.id
        )
    )
    if row is not None:
        await db.delete(row)
        await db.commit()


@router.get("/apps/{app_id}/installations")
async def app_installations(
    app_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    app = await _app_owner(db, app_id, user)
    tokens = (
        await db.scalars(
            select(BotToken).where(
                BotToken.app_id == app.id, BotToken.revoked.is_(False)
            )
        )
    ).all()
    servers = {
        row.id: row
        for row in (
            await db.scalars(
                select(Server).where(
                    Server.id.in_([token.server_id for token in tokens] or [""])
                )
            )
        ).all()
    }
    return [
        {
            "server_id": token.server_id,
            "server_name": servers[token.server_id].name
            if token.server_id in servers
            else "已删除服务器",
            "installed_at": _iso(token.created_at),
        }
        for token in tokens
    ]


@router.get("/apps/{app_id}/analytics")
async def app_analytics(
    app_id: str,
    days: int = Query(default=7, ge=1, le=90),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _app_owner(db, app_id, user)
    tokens = list(
        (await db.scalars(select(BotToken).where(BotToken.app_id == app.id))).all()
    )
    def as_utc(value: datetime) -> datetime:
        return value.replace(tzinfo=UTC) if value.tzinfo is None else value

    install_dates: dict[str, datetime] = {}
    active_servers: set[str] = set()
    for token in tokens:
        installed = as_utc(token.created_at)
        current = install_dates.get(token.server_id)
        if current is None or installed < current:
            install_dates[token.server_id] = installed
        if not token.revoked:
            active_servers.add(token.server_id)
    server_ids = set(install_dates)
    cutoff = utcnow() - timedelta(days=days)
    per_server: dict[str, int] = {server_id: 0 for server_id in server_ids}
    per_day_messages: dict[str, int] = {}
    if server_ids:
        rows = (
            await db.execute(
                select(Message.created_at, Channel.server_id)
                .join(Channel, Channel.id == Message.channel_id)
                .where(
                    Message.author_id == app.bot_user_id,
                    Message.deleted_at.is_(None),
                    Message.created_at >= cutoff,
                    Channel.server_id.in_(server_ids),
                )
            )
        ).all()
        for created_at, server_id in rows:
            per_server[server_id] = per_server.get(server_id, 0) + 1
            key = created_at.date().isoformat()
            per_day_messages[key] = per_day_messages.get(key, 0) + 1

    today = utcnow().date()
    daily = []
    for offset in range(days - 1, -1, -1):
        day = today - timedelta(days=offset)
        key = day.isoformat()
        daily.append(
            {
                "date": key,
                "messages": per_day_messages.get(key, 0),
                "installations": sum(
                    1
                    for installed in install_dates.values()
                    if as_utc(installed).date() == day
                ),
            }
        )

    server_rows = {
        row.id: row
        for row in (
            await db.scalars(select(Server).where(Server.id.in_(server_ids or {""})))
        ).all()
    }
    servers = [
        {
            "server_id": server_id,
            "server_name": server_rows[server_id].name
            if server_id in server_rows
            else "已删除服务器",
            "messages": per_server.get(server_id, 0),
            "installed_at": _iso(install_dates[server_id]),
            "active": server_id in active_servers,
        }
        for server_id in server_ids
    ]
    servers.sort(key=lambda item: (-item["messages"], item["server_name"].lower()))

    return {
        "days": days,
        "total_installations": len(server_ids),
        "active_installations": len(active_servers),
        "new_installations": sum(
            1 for installed in install_dates.values() if as_utc(installed) >= cutoff
        ),
        "total_messages": sum(per_server.values()),
        "active_servers": sum(1 for count in per_server.values() if count > 0),
        "daily": daily,
        "servers": servers[:10],
    }


@router.post("/apps/{app_id}/installations/{server_id}/token")
async def rotate_app_token(
    app_id: str,
    server_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    app = await _app_owner(db, app_id, user)
    tokens = (
        await db.scalars(
            select(BotToken).where(
                BotToken.app_id == app.id,
                BotToken.server_id == server_id,
                BotToken.revoked.is_(False),
            )
        )
    ).all()
    if not tokens:
        raise not_found("安装")
    for token in tokens:
        token.revoked = True
        hub.close_token(token.id)
    raw = secrets.token_hex(32)
    db.add(
        BotToken(
            id=new_id(),
            app_id=app.id,
            bot_user_id=app.bot_user_id,
            server_id=server_id,
            token_hash=_digest(raw),
            permissions=tokens[0].permissions,
        )
    )
    await db.commit()
    return {"token": raw, "server_id": server_id}

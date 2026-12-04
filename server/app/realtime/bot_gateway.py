"""Bot Gateway：/ws/bot?token=<bot_token>&since=<event_id>&intents=<events>

与用户 Gateway 分离：只推送安装所在服务器的事件，并按安装权限与 intents
过滤。Bot 无 JWT 过期时间，但同样需要每 60 秒发送 PING 保活。
"""

import asyncio
import contextlib
import hashlib
import json
from typing import Any

from fastapi import APIRouter, Query, WebSocket, WebSocketDisconnect
from sqlalchemy import select

from app.config import settings
from app.db import SessionLocal
from app.models import BotApplication, BotToken, GatewayEvent, ServerMember, User
from app.realtime.events import DOWNLINK_EVENTS, Event, envelope
from app.realtime.gateway import _cursor_expired, _event_cursor
from app.realtime.hub import Connection, hub
from app.services.permissions import effective_permissions

router = APIRouter()

# 事件 -> 需要的安装权限；未列出的服务器事件默认需要 VIEW_CHANNEL
BOT_EVENT_PERMISSION = {
    Event.MESSAGE_CREATE: "READ_MESSAGE_HISTORY",
    Event.MESSAGE_UPDATE: "READ_MESSAGE_HISTORY",
    Event.MESSAGE_DELETE: "READ_MESSAGE_HISTORY",
    Event.MESSAGE_REACTION_ADD: "READ_MESSAGE_HISTORY",
    Event.MESSAGE_REACTION_REMOVE: "READ_MESSAGE_HISTORY",
    Event.TYPING_START: "READ_MESSAGE_HISTORY",
    Event.ROLE_CREATE: "MANAGE_SERVER",
    Event.ROLE_UPDATE: "MANAGE_SERVER",
    Event.ROLE_DELETE: "MANAGE_SERVER",
    Event.INVITE_CREATE: "MANAGE_SERVER",
    Event.INVITE_DELETE: "MANAGE_SERVER",
    Event.AUTOMOD_RULE_CREATE: "MANAGE_SERVER",
    Event.AUTOMOD_RULE_UPDATE: "MANAGE_SERVER",
    Event.AUTOMOD_RULE_DELETE: "MANAGE_SERVER",
    Event.AUDIT_ENTRY_CREATE: "MANAGE_SERVER",
    Event.VOICE_STATE_UPDATE: "CONNECT",
    Event.STAGE_UPDATE: "CONNECT",
}
DEFAULT_BOT_PERMISSION = "VIEW_CHANNEL"


def required_permission(event: str) -> str:
    return BOT_EVENT_PERMISSION.get(event, DEFAULT_BOT_PERMISSION)


def allowed_events(permissions: set[str], intents: str) -> set[str]:
    allowed = {
        event for event in DOWNLINK_EVENTS if required_permission(event) in permissions
    }
    requested = {item.strip() for item in intents.split(",") if item.strip()}
    if requested:
        allowed &= requested
    return allowed


async def _authorize_bot(token: str) -> tuple[BotToken, User, BotApplication | None] | None:
    if not token:
        return None
    async with SessionLocal() as db:
        row = await db.scalar(
            select(BotToken).where(
                BotToken.token_hash == hashlib.sha256(token.encode()).hexdigest(),
                BotToken.revoked.is_(False),
            )
        )
        if row is None:
            return None
        user = await db.get(User, row.bot_user_id)
        if user is None or not user.is_bot:
            return None
        member = await db.get(ServerMember, (row.server_id, row.bot_user_id))
        if member is None:
            return None
        app = await db.get(BotApplication, row.app_id) if row.app_id else None
        if app is not None and app.scopes and "bot" not in app.scopes:
            return None
        return row, user, app


async def _granted_permissions(row: BotToken) -> set[str]:
    if row.permissions is not None:
        return set(row.permissions)
    # 旧令牌没有安装权限清单：回落到 Bot 用户的服务器角色权限
    async with SessionLocal() as db:
        return await effective_permissions(db, row.server_id, row.bot_user_id)


async def _bot_events_since(since: str, server_id: str, allow: set[str]) -> list[GatewayEvent]:
    if not allow:
        return []
    async with SessionLocal() as db:
        return list(
            (
                await db.scalars(
                    select(GatewayEvent)
                    .where(
                        GatewayEvent.id > since,
                        GatewayEvent.scope_kind == "server",
                        GatewayEvent.scope_id == server_id,
                        GatewayEvent.event.in_(allow),
                    )
                    .order_by(GatewayEvent.id)
                    .limit(501)
                )
            ).all()
        )


@router.websocket("/ws/bot")
async def bot_gateway(
    ws: WebSocket,
    token: str = Query(default=""),
    since: str = Query(default=""),
    intents: str = Query(default=""),
) -> None:
    authorized = await _authorize_bot(token)
    if authorized is None:
        await ws.close(code=4001, reason="unauthorized")
        return
    row, user, app = authorized
    permissions = await _granted_permissions(row)
    allow = allowed_events(permissions, intents)

    await ws.accept()
    conn = Connection(
        ws=ws,
        user_id=user.id,
        servers={row.server_id},
        event_allow=allow,
        token_id=row.id,
    )
    hub.add(conn)

    replayed = False
    if since and not _cursor_expired(since):
        events = await _bot_events_since(since, row.server_id, allow)
        if len(events) <= 500:
            replayed = True
            async with conn.lock:
                for event in events:
                    with contextlib.suppress(Exception):
                        await ws.send_text(envelope(event.event, event.payload or {}, event.id))

    if not replayed:
        await conn.send(
            Event.READY,
            {
                "bot": {
                    "id": user.id,
                    "name": user.display_name,
                    "app_id": app.id if app else None,
                },
                "server_id": row.server_id,
                "permissions": sorted(permissions),
                "intents": sorted(allow),
                "heartbeat_interval": settings.gateway_heartbeat_timeout_seconds * 1000,
                "event_cursor": await _event_cursor(),
                "replayed": replayed,
                "gap": bool(since) and not replayed,
            },
        )

    try:
        while True:
            try:
                raw = await asyncio.wait_for(
                    ws.receive_text(), timeout=settings.gateway_heartbeat_timeout_seconds
                )
            except TimeoutError:
                await ws.close(code=4001, reason="heartbeat timeout")
                return
            try:
                msg = json.loads(raw)
            except json.JSONDecodeError:
                await conn.send(Event.ERROR, {"message": "invalid json"})
                continue
            op = msg.get("op")
            data: dict[str, Any] = msg.get("d") or {}
            if op == "PING":
                await conn.send(Event.PONG, {"t": data.get("t")})
            else:
                await conn.send(Event.ERROR, {"message": f"unsupported op: {op}"})
    except WebSocketDisconnect:
        pass
    finally:
        hub.remove(conn)
        with contextlib.suppress(Exception):
            await ws.close()


__all__ = [
    "BOT_EVENT_PERMISSION",
    "allowed_events",
    "bot_gateway",
    "required_permission",
    "router",
]

import base64
import hashlib
import json
import logging
from datetime import timedelta

import jwt
from fastapi import APIRouter, Depends, Request, status
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db, utcnow
from app.deps import (
    ChannelContext,
    ServerContext,
    channel_context,
    current_user,
    server_context,
)
from app.errors import bad_request, conflict, forbidden, not_found, unauthorized
from app.ids import new_id
from app.livekit import rooms as livekit_rooms
from app.livekit.token import build_token, server_room
from app.models import Channel, Server, User, VoiceParticipant, VoiceSession
from app.realtime.bus import bus
from app.realtime.events import Event
from app.services import audit, guild_admin

router = APIRouter(tags=["voice"])
log = logging.getLogger("server.voice")


def _close_session(db: AsyncSession, room: str, row: VoiceParticipant) -> None:
    parts = room.split(":")
    if len(parts) != 3 or parts[0] != "srv":
        return
    left_at = utcnow()
    joined_at = row.joined_at
    if joined_at.tzinfo is None:
        joined_at = joined_at.replace(tzinfo=left_at.tzinfo)
    try:
        duration = int(max(0.0, (left_at - joined_at).total_seconds()))
    except TypeError:
        duration = 0
    db.add(
        VoiceSession(
            id=new_id(),
            server_id=parts[1],
            channel_id=parts[2],
            user_id=row.user_id,
            joined_at=joined_at,
            left_at=left_at,
            duration_secs=duration,
        )
    )


def _peak_concurrency(rows: list[VoiceSession]) -> int:
    """按会话起止事件扫描同时在线峰值；同一时刻先离开再加入。"""
    events: list[tuple[float, int]] = []
    for row in rows:
        joined = row.joined_at
        left = row.left_at
        if joined.tzinfo is None:
            joined = joined.replace(tzinfo=left.tzinfo)
        if left.tzinfo is None:
            left = left.replace(tzinfo=joined.tzinfo)
        events.append((joined.timestamp(), 1))
        events.append((left.timestamp(), -1))
    current = 0
    peak = 0
    for _, delta in sorted(events, key=lambda item: (item[0], item[1])):
        current += delta
        peak = max(peak, current)
    return peak


async def _voice_rows(
    db: AsyncSession,
    server_id: str,
    days: int,
    channel_id: str | None,
    user_id: str | None,
) -> list[VoiceSession]:
    since = utcnow() - timedelta(days=days)
    rows = list(
        (
            await db.scalars(
                select(VoiceSession)
                .where(
                    VoiceSession.server_id == server_id,
                    VoiceSession.left_at >= since,
                )
                .order_by(VoiceSession.left_at.desc())
            )
        ).all()
    )
    if channel_id:
        rows = [row for row in rows if row.channel_id == channel_id]
    if user_id:
        rows = [row for row in rows if row.user_id == user_id]
    return rows


async def _session_names(
    db: AsyncSession, rows: list[VoiceSession]
) -> tuple[dict[str, str], dict[str, str]]:
    user_ids = {row.user_id for row in rows}
    channel_ids = {row.channel_id for row in rows}
    user_rows = (
        await db.scalars(select(User).where(User.id.in_(list(user_ids) or [""])))
    ).all()
    channel_rows = (
        await db.scalars(
            select(Channel).where(Channel.id.in_(list(channel_ids) or [""]))
        )
    ).all()
    user_names = {user.id: user.display_name or user.username for user in user_rows}
    channel_names = {channel.id: channel.name for channel in channel_rows}
    return user_names, channel_names


def _session_item(
    row: VoiceSession,
    user_names: dict[str, str],
    channel_names: dict[str, str],
) -> dict:
    return {
        "id": row.id,
        "user_id": row.user_id,
        "name": user_names.get(row.user_id, row.user_id),
        "channel_id": row.channel_id,
        "channel_name": channel_names.get(row.channel_id, row.channel_id),
        "joined_at": row.joined_at.isoformat(),
        "left_at": row.left_at.isoformat(),
        "duration_secs": row.duration_secs,
    }


async def _participants(db: AsyncSession, room: str) -> list[dict]:
    rows = (await db.scalars(select(VoiceParticipant).where(VoiceParticipant.room == room))).all()
    users = {
        u.id: u for u in (await db.scalars(select(User).where(User.id.in_([r.user_id for r in rows] or [""])))).all()
    }
    return [
        {
            "user_id": r.user_id,
            "name": users[r.user_id].display_name if r.user_id in users else "已注销",
            "color": users[r.user_id].avatar_color if r.user_id in users else 0x808080,
            "mic": r.mic,
            "camera": r.camera,
            "screen": r.screen,
            "deaf": r.deaf,
            "server_deaf": r.server_deaf,
            "server_muted": r.server_muted,
            "joined_at": r.joined_at.isoformat(),
        }
        for r in rows
    ]


@router.post("/channels/{channel_id}/voice/join")
async def join_voice(ctx: ChannelContext = Depends(channel_context), db: AsyncSession = Depends(get_db)) -> dict:
    if ctx.channel.kind not in ("voice", "stage"):
        raise not_found("语音频道")
    ctx.require("CONNECT_VOICE")

    room = server_room(ctx.server_id, ctx.channel.id)
    row = await db.get(VoiceParticipant, (room, ctx.user.id))
    if row is None and ctx.channel.user_limit > 0:
        current = (
            await db.scalars(
                select(VoiceParticipant.user_id).where(VoiceParticipant.room == room)
            )
        ).all()
        if len(current) >= ctx.channel.user_limit:
            raise conflict("语音频道人数已达上限", "channel_id")
    token = build_token(
        identity=ctx.user.id,
        name=ctx.user.display_name,
        room=room,
        metadata={"color": ctx.user.avatar_color},
    )

    if row is None:
        db.add(VoiceParticipant(room=room, user_id=ctx.user.id))
        await db.commit()

    participants = await _participants(db, room)
    await bus.to_server(
        ctx.server_id,
        Event.VOICE_STATE_UPDATE,
        {"channel_id": ctx.channel.id, "room": room, "participants": participants},
    )
    return {
        "token": token,
        "url": settings.livekit_url,
        "room": room,
        "participants": participants,
    }


@router.post("/channels/{channel_id}/voice/leave", status_code=status.HTTP_204_NO_CONTENT)
async def leave_voice(ctx: ChannelContext = Depends(channel_context), db: AsyncSession = Depends(get_db)) -> None:
    room = server_room(ctx.server_id, ctx.channel.id)
    row = await db.get(VoiceParticipant, (room, ctx.user.id))
    if row is not None:
        _close_session(db, room, row)
        await db.delete(row)
        await db.commit()
    participants = await _participants(db, room)
    await bus.to_server(
        ctx.server_id,
        Event.VOICE_STATE_UPDATE,
        {"channel_id": ctx.channel.id, "room": room, "participants": participants},
    )


@router.get("/channels/{channel_id}/voice/permissions")
async def voice_permissions(
    ctx: ChannelContext = Depends(channel_context), db: AsyncSession = Depends(get_db)
) -> dict:
    if ctx.channel.kind != "voice":
        raise not_found("语音频道")
    ctx.require("CONNECT_VOICE")
    from app.services.permissions import has_permission

    manage_channels = await has_permission(
        db, ctx.server_id, ctx.user.id, "MANAGE_CHANNELS"
    )
    return {
        "manage_channels": manage_channels,
        "mute_members": manage_channels
        or await has_permission(db, ctx.server_id, ctx.user.id, "MUTE_MEMBERS"),
        "deafen_members": manage_channels
        or await has_permission(db, ctx.server_id, ctx.user.id, "DEAFEN_MEMBERS"),
        "move_members": manage_channels
        or await has_permission(db, ctx.server_id, ctx.user.id, "MOVE_MEMBERS"),
        "use_soundboard": "USE_SOUNDBOARD" in ctx.perms,
    }


@router.get("/channels/{channel_id}/voice/participants")
async def voice_participants(
    ctx: ChannelContext = Depends(channel_context), db: AsyncSession = Depends(get_db)
) -> list[dict]:
    room = server_room(ctx.server_id, ctx.channel.id)
    return await _participants(db, room)


@router.patch("/voice/{room}/participants/{identity}")
async def moderate_participant(
    room: str,
    identity: str,
    body: dict,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    # room 形如 srv:{server}:{channel}，从房间名反查服务器做权限校验
    parts = room.split(":")
    if len(parts) != 3 or parts[0] != "srv":
        raise not_found("房间")
    server_id = parts[1]
    from app.services.permissions import assert_can_act, has_permission

    action = body.get("action", "mute")
    manage_channels = await has_permission(db, server_id, user.id, "MANAGE_CHANNELS")
    if action in {"move", "remove"}:
        allowed = manage_channels or await has_permission(
            db, server_id, user.id, "MOVE_MEMBERS"
        )
        required = "MOVE_MEMBERS"
    elif action in {"deafen", "undeafen"}:
        allowed = manage_channels or await has_permission(
            db, server_id, user.id, "DEAFEN_MEMBERS"
        )
        required = "DEAFEN_MEMBERS"
    elif action in {"mute", "unmute", "camera_on", "camera_off", "screen_on", "screen_off"}:
        allowed = manage_channels or await has_permission(
            db, server_id, user.id, "MUTE_MEMBERS"
        )
        required = "MUTE_MEMBERS"
    else:
        allowed = manage_channels
        required = "MANAGE_CHANNELS"
    if not allowed:
        raise forbidden(required)

    row = await db.get(VoiceParticipant, (room, identity))
    if row is None:
        raise not_found("参与者")

    if identity != user.id:
        server = await db.get(Server, server_id)
        owner_id = server.owner_id if server is not None else ""
        actor_top = await guild_admin.member_top_position(db, server_id, user.id, owner_id)
        target_top = await guild_admin.member_top_position(
            db, server_id, identity, owner_id
        )
        assert_can_act(actor_top, target_top, "操作")

    target_channel: Channel | None = None
    if action == "move":
        target_channel_id = str(body.get("channel_id") or "").strip()
        if not target_channel_id:
            raise bad_request("请选择目标语音频道", "channel_id")
        if target_channel_id == parts[2]:
            raise bad_request("目标频道与当前频道相同", "channel_id")
        target_channel = await db.get(Channel, target_channel_id)
        if (
            target_channel is None
            or target_channel.server_id != server_id
            or target_channel.kind not in {"voice", "stage"}
        ):
            raise not_found("目标语音频道")

    roomservice_ok = False
    if livekit_rooms.enabled() and action not in {"deafen", "undeafen"}:
        # 真实部署：先调 RoomService，成功后状态由 webhook 回写
        if action in {"remove", "move"}:
            roomservice_ok = await livekit_rooms.remove_participant(room, identity)
        elif action in {"mute", "unmute"}:
            roomservice_ok = await livekit_rooms.mute_published_track(room, identity, action == "mute")

    if action in {"deafen", "undeafen"}:
        row.server_deaf = action == "deafen"
    elif action == "mute":
        row.server_muted = True
        row.mic = False
    elif action == "unmute":
        row.server_muted = False
        row.mic = True
    elif action == "move":
        # 移动后旧房间立即移除投影；目标客户端收到广播后重新 join 新频道。
        await db.delete(row)
    elif not roomservice_ok:
        # 未启用或 RoomService 不可达：回退 Demo 投影
        if action == "remove":
            await db.delete(row)
        elif action in {"camera_on", "camera_off"}:
            row.camera = action == "camera_on"
        elif action in {"screen_on", "screen_off"}:
            row.screen = action == "screen_on"
        else:
            row.mic = not row.mic
    labels = {
        "mute": "静音",
        "unmute": "取消静音",
        "remove": "移出",
        "move": "移动",
        "camera_off": "关闭摄像头",
        "camera_on": "开启摄像头",
        "screen_off": "停止共享",
        "screen_on": "开启共享",
        "deafen": "服务器 Deafen",
        "undeafen": "解除服务器 Deafen",
    }
    target_user = await db.get(User, identity)
    target_name = target_user.display_name if target_user else identity
    audit_message = f"{labels.get(action, action)}了语音参与者 {target_name}"
    if target_channel is not None:
        audit_message = f"{audit_message} → {target_channel.name}"
    audit.log(
        db,
        server_id,
        user.id,
        audit.KIND_VOICE,
        audit_message,
        identity,
    )
    await db.commit()

    # 真实部署在此调用 LiveKit RoomService.MutePublishedTrack / RemoveParticipant，
    # 成功后再由 webhook 回写；Demo 直接改本地投影表。
    participants = await _participants(db, room)
    moderated = {"user_id": identity, "action": action}
    if target_channel is not None:
        moderated["target_channel_id"] = target_channel.id
    await bus.to_server(
        server_id,
        Event.VOICE_STATE_UPDATE,
        {
            "room": room,
            "participants": participants,
            "moderated": moderated,
        },
    )
    return {"ok": True, "action": action}


@router.put("/voice/{room}/me", status_code=status.HTTP_204_NO_CONTENT)
async def update_my_voice_state(
    room: str, body: dict, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> None:
    row = await db.get(VoiceParticipant, (room, user.id))
    if row is None:
        raise not_found("参与者")
    if "mic" in body:
        # 管理员服务器静音期间忽略本人开麦请求；仅管理员可解除。
        row.mic = False if row.server_muted else bool(body["mic"])
    if "camera" in body:
        row.camera = bool(body["camera"])
    if "screen" in body:
        row.screen = bool(body["screen"])
    if "deaf" in body:
        row.deaf = bool(body["deaf"])
    await db.commit()
    parts = room.split(":")
    if len(parts) == 3 and parts[0] == "srv":
        await bus.to_server(
            parts[1],
            Event.VOICE_STATE_UPDATE,
            {"room": room, "participants": await _participants(db, room)},
        )


@router.get("/servers/{server_id}/voice/analytics/sessions")
async def voice_analytics_sessions(
    days: int = 7,
    channel_id: str | None = None,
    user_id: str | None = None,
    limit: int = 20,
    offset: int = 0,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """语音会话明细分页，支持按时间范围、频道与成员筛选。"""
    ctx.require("MANAGE_SERVER")
    days = max(1, min(days, 90))
    limit = max(1, min(limit, 50))
    offset = max(0, offset)
    rows = await _voice_rows(db, ctx.server.id, days, channel_id, user_id)
    page = rows[offset : offset + limit]
    user_names, channel_names = await _session_names(db, page)
    return {
        "total": len(rows),
        "limit": limit,
        "offset": offset,
        "items": [
            _session_item(row, user_names, channel_names) for row in page
        ],
    }


@router.get("/servers/{server_id}/voice/analytics")
async def voice_analytics(
    days: int = 7,
    channel_id: str | None = None,
    user_id: str | None = None,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """服务器语音使用统计：会话数、时长、独立用户、趋势与排行，可按频道/成员筛选。"""
    ctx.require("MANAGE_SERVER")
    days = max(1, min(days, 90))
    rows = await _voice_rows(db, ctx.server.id, days, channel_id, user_id)
    total_seconds = sum(row.duration_secs for row in rows)
    users = {row.user_id for row in rows}
    daily: dict[str, dict[str, int]] = {}
    channels: dict[str, dict[str, int]] = {}
    per_user: dict[str, dict[str, int]] = {}
    for row in rows:
        key = row.left_at.date().isoformat()
        day = daily.setdefault(key, {"sessions": 0, "seconds": 0})
        day["sessions"] += 1
        day["seconds"] += row.duration_secs
        channel = channels.setdefault(row.channel_id, {"sessions": 0, "seconds": 0})
        channel["sessions"] += 1
        channel["seconds"] += row.duration_secs
        user = per_user.setdefault(row.user_id, {"sessions": 0, "seconds": 0})
        user["sessions"] += 1
        user["seconds"] += row.duration_secs
    user_names, channel_names = await _session_names(db, rows)
    top_channels = sorted(
        (
            {
                "channel_id": channel_id,
                "name": channel_names.get(channel_id, channel_id),
                "sessions": value["sessions"],
                "seconds": value["seconds"],
            }
            for channel_id, value in channels.items()
        ),
        key=lambda item: (-item["seconds"], item["channel_id"]),
    )[:5]
    top_users = sorted(
        (
            {
                "user_id": user_id,
                "name": user_names.get(user_id, user_id),
                "sessions": value["sessions"],
                "seconds": value["seconds"],
            }
            for user_id, value in per_user.items()
        ),
        key=lambda item: (-item["seconds"], -item["sessions"], item["user_id"]),
    )[:5]
    recent_sessions = [
        _session_item(row, user_names, channel_names) for row in rows[:20]
    ]
    return {
        "days": days,
        "totals": {
            "sessions": len(rows),
            "seconds": total_seconds,
            "unique_users": len(users),
            "average_seconds": int(total_seconds / len(rows)) if rows else 0,
            "peak_concurrency": _peak_concurrency(rows),
        },
        "daily": [
            {"date": date, **value}
            for date, value in sorted(daily.items())
        ],
        "channels": top_channels,
        "top_users": top_users,
        "recent_sessions": recent_sessions,
    }


@router.post("/livekit/webhook", status_code=status.HTTP_200_OK)
async def livekit_webhook(request: Request, db: AsyncSession = Depends(get_db)) -> dict:
    """LiveKit 回调：验签 → 同步 voice_participants → 广播。"""
    auth = request.headers.get("authorization", "")
    token = auth.removeprefix("Bearer ").strip()
    raw = await request.body()
    if not token:
        raise unauthorized("缺少 webhook 签名")

    try:
        # 容器/宿主机时钟可能有几秒偏差：不校验 iat，并给 nbf/exp 留 30s 余量
        claims = jwt.decode(
            token,
            settings.livekit_api_secret,
            algorithms=["HS256"],
            options={"verify_iat": False},
            leeway=30,
        )
    except jwt.InvalidTokenError as error:
        log.warning("livekit webhook jwt invalid: %s", error)
        raise unauthorized("webhook 签名无效") from None

    digest = base64.b64encode(hashlib.sha256(raw).digest()).decode()
    if claims.get("sha256") != digest:
        log.warning(
            "livekit webhook digest mismatch len_raw=%d", len(raw)
        )
        raise unauthorized("webhook 内容校验失败")

    event = json.loads(raw or b"{}")
    kind = event.get("event")
    log.info(
        "livekit webhook event=%s room=%s identity=%s track=%s",
        kind,
        (event.get("room") or {}).get("name", ""),
        (event.get("participant") or {}).get("identity", ""),
        json.dumps(event.get("track") or {}, ensure_ascii=False)[:200],
    )
    room = (event.get("room") or {}).get("name", "")
    identity = (event.get("participant") or {}).get("identity", "")
    if not room or not identity:
        return {"ok": True, "ignored": True}

    if kind == "participant_joined":
        if await db.get(VoiceParticipant, (room, identity)) is None:
            db.add(VoiceParticipant(room=room, user_id=identity))
    elif kind == "participant_left":
        row = await db.get(VoiceParticipant, (room, identity))
        if row is not None:
            _close_session(db, room, row)
            await db.delete(row)
    elif kind in {"track_published", "track_unpublished"}:
        row = await db.get(VoiceParticipant, (room, identity))
        track = event.get("track") or {}
        # LiveKit 的 type 是 AUDIO/VIDEO，具体来源在 source 字段
        source = (track.get("source") or track.get("type") or "").upper()
        published = kind == "track_published"
        if row is not None:
            if source == "MICROPHONE":
                row.mic = published
            elif source == "CAMERA":
                row.camera = published
            elif source in {"SCREEN_SHARE", "SCREEN_SHARE_AUDIO"}:
                row.screen = published
    elif kind == "room_finished":
        for row in (await db.scalars(select(VoiceParticipant).where(VoiceParticipant.room == room))).all():
            _close_session(db, room, row)
            await db.delete(row)
    else:
        return {"ok": True, "ignored": True}

    row_check = await db.scalar(select(VoiceParticipant).where(VoiceParticipant.room == room).limit(1))
    await db.commit()

    parts = room.split(":")
    if len(parts) == 3 and parts[0] == "srv":
        payload = {"room": room, "participants": await _participants(db, room), "at": utcnow().isoformat()}
        await bus.to_server(parts[1], Event.VOICE_STATE_UPDATE, payload)
    return {"ok": True, "empty": row_check is None and kind != "participant_joined"}

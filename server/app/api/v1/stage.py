"""Stage 频道：主题、发言者、听众与上麦申请。"""

from fastapi import APIRouter, Depends, status
from pydantic import BaseModel, Field
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import ChannelContext, channel_context, current_user
from app.errors import conflict, forbidden, not_found
from app.ids import new_id
from app.livekit import rooms as livekit_rooms
from app.livekit.token import server_room
from app.models import StageInstance, StageMember, User
from app.realtime.bus import bus
from app.realtime.events import Event
from app.services.permissions import effective_permissions

router = APIRouter(tags=["stage"])


class StageCreate(BaseModel):
    topic: str = Field(min_length=1, max_length=200)


class StagePromote(BaseModel):
    role: str = Field(pattern="^(speaker|audience)$")


def _iso(value):  # noqa: ANN001
    return value.isoformat().replace("+00:00", "Z") if value else None


async def _active_stage(db: AsyncSession, channel_id: str) -> StageInstance | None:
    return await db.scalar(
        select(StageInstance)
        .where(StageInstance.channel_id == channel_id, StageInstance.state == "live")
        .order_by(StageInstance.id.desc())
        .limit(1)
    )


async def _stage_out(db: AsyncSession, stage: StageInstance) -> dict:
    rows = (
        await db.execute(
            select(StageMember, User)
            .join(User, User.id == StageMember.user_id)
            .where(StageMember.stage_id == stage.id)
            .order_by(StageMember.joined_at)
        )
    ).all()
    members = [
        {
            "id": user.id,
            "name": user.display_name,
            "color": user.avatar_color,
            "role": member.role,
        }
        for member, user in rows
    ]
    return {
        "id": stage.id,
        "channel_id": stage.channel_id,
        "server_id": stage.server_id,
        "topic": stage.topic,
        "state": stage.state,
        "started_by": stage.started_by,
        "created_at": _iso(stage.created_at),
        "members": members,
        "speakers": [m for m in members if m["role"] == "speaker"],
        "audience": [m for m in members if m["role"] == "audience"],
        "requests": [m for m in members if m["role"] == "requested"],
    }


async def _broadcast(db: AsyncSession, stage: StageInstance) -> None:
    await bus.to_server(
        stage.server_id, Event.STAGE_UPDATE, {"stage": await _stage_out(db, stage)}
    )


async def _stage_for_user(db: AsyncSession, stage_id: str, user: User) -> StageInstance:
    stage = await db.get(StageInstance, stage_id)
    if stage is None or stage.state != "live":
        raise not_found("Stage")
    perms = await effective_permissions(db, stage.server_id, user.id, stage.channel_id)
    if "VIEW_CHANNEL" not in perms:
        raise not_found("Stage")
    return stage


async def _upsert_member(
    db: AsyncSession, stage_id: str, user_id: str, role: str
) -> StageMember:
    row = await db.get(StageMember, (stage_id, user_id))
    if row is None:
        row = StageMember(stage_id=stage_id, user_id=user_id, role=role)
        db.add(row)
    else:
        row.role = role
    return row


@router.get("/channels/{channel_id}/stage")
async def get_stage(
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if ctx.channel.kind != "stage":
        raise not_found("Stage")
    stage = await _active_stage(db, ctx.channel.id)
    return {"stage": await _stage_out(db, stage) if stage else None}


@router.post("/channels/{channel_id}/stage", status_code=status.HTTP_201_CREATED)
async def start_stage(
    body: StageCreate,
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if ctx.channel.kind != "stage":
        raise not_found("Stage")
    ctx.require("MANAGE_CHANNELS")
    if await _active_stage(db, ctx.channel.id) is not None:
        raise conflict("该 Stage 已有进行中的活动", "channel_id")
    stage = StageInstance(
        id=new_id(),
        channel_id=ctx.channel.id,
        server_id=ctx.server_id,
        topic=body.topic.strip(),
        state="live",
        started_by=ctx.user.id,
    )
    db.add(stage)
    await db.flush()
    await _upsert_member(db, stage.id, ctx.user.id, "speaker")
    await db.commit()
    await _broadcast(db, stage)
    return {"stage": await _stage_out(db, stage)}


@router.post("/stages/{stage_id}/join", status_code=status.HTTP_204_NO_CONTENT)
async def join_stage(
    stage_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    stage = await _stage_for_user(db, stage_id, user)
    await _upsert_member(db, stage.id, user.id, "audience")
    await db.commit()
    await livekit_rooms.mute_published_track(
        server_room(stage.server_id, stage.channel_id), user.id, True
    )
    await _broadcast(db, stage)


@router.post("/stages/{stage_id}/request", status_code=status.HTTP_204_NO_CONTENT)
async def request_to_speak(
    stage_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    stage = await _stage_for_user(db, stage_id, user)
    row = await db.get(StageMember, (stage.id, user.id))
    if row is not None and row.role == "speaker":
        return
    perms = await effective_permissions(db, stage.server_id, user.id, stage.channel_id)
    if "REQUEST_TO_SPEAK" not in perms:
        raise forbidden("REQUEST_TO_SPEAK")
    await _upsert_member(db, stage.id, user.id, "requested")
    await db.commit()
    await _broadcast(db, stage)


@router.post("/stages/{stage_id}/speakers/{user_id}", status_code=status.HTTP_204_NO_CONTENT)
async def promote_speaker(
    stage_id: str,
    user_id: str,
    body: StagePromote,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    stage = await _stage_for_user(db, stage_id, user)
    perms = await effective_permissions(db, stage.server_id, user.id, stage.channel_id)
    if stage.started_by != user.id and "MANAGE_CHANNELS" not in perms:
        raise forbidden("MANAGE_CHANNELS")
    await _upsert_member(db, stage.id, user_id, body.role)
    await db.commit()
    await livekit_rooms.mute_published_track(
        server_room(stage.server_id, stage.channel_id),
        user_id,
        body.role != "speaker",
    )
    await _broadcast(db, stage)


@router.post("/stages/{stage_id}/leave", status_code=status.HTTP_204_NO_CONTENT)
async def leave_stage(
    stage_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    stage = await _stage_for_user(db, stage_id, user)
    row = await db.get(StageMember, (stage.id, user.id))
    if row is not None:
        await db.delete(row)
        await db.commit()
        await _broadcast(db, stage)


@router.post("/stages/{stage_id}/end", status_code=status.HTTP_204_NO_CONTENT)
async def end_stage(
    stage_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    stage = await _stage_for_user(db, stage_id, user)
    perms = await effective_permissions(db, stage.server_id, user.id, stage.channel_id)
    if stage.started_by != user.id and "MANAGE_CHANNELS" not in perms:
        raise forbidden("MANAGE_CHANNELS")
    stage.state = "ended"
    stage.ended_at = utcnow()
    await db.commit()
    await bus.to_server(
        stage.server_id,
        Event.STAGE_UPDATE,
        {"stage": {**await _stage_out(db, stage), "state": "ended"}},
    )

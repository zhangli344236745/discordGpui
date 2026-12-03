"""封禁申诉：被封禁用户提交，管理员审核；通过后自动解封。"""

from __future__ import annotations

from fastapi import APIRouter, Depends, status
from pydantic import BaseModel, Field
from sqlalchemy import delete, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import ServerContext, current_user, server_context
from app.errors import ApiError, ErrorCode, not_found
from app.models import Appeal, Ban, Server, User
from app.services import audit, guild_admin, notifications

router = APIRouter(tags=["appeals"])


class AppealCreate(BaseModel):
    reason: str = Field(min_length=10, max_length=1000)


class AppealReview(BaseModel):
    status: str = Field(pattern="^(approved|rejected)$")
    note: str = Field(default="", max_length=500)


def _out(row: Appeal, user: User | None) -> dict:
    return {
        "id": row.id,
        "user_id": row.user_id,
        "name": user.display_name if user else "已注销用户",
        "color": user.avatar_color if user else 0x99AAB5,
        "reason": row.reason,
        "status": row.status,
        "review_note": row.review_note,
        "created_at": row.created_at.isoformat(),
        "reviewed_at": row.reviewed_at.isoformat() if row.reviewed_at else None,
    }


@router.post("/servers/{server_id}/appeals", status_code=status.HTTP_201_CREATED)
async def create_appeal(
    server_id: str,
    body: AppealCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    server = await db.get(Server, server_id)
    if server is None:
        raise not_found("服务器")
    if not await guild_admin.is_banned(db, server_id, user.id):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "你未被该服务器封禁", "server_id")
    existing = await db.scalar(
        select(Appeal).where(
            Appeal.server_id == server_id,
            Appeal.user_id == user.id,
            Appeal.status == "pending",
        )
    )
    if existing is not None:
        return _out(existing, user)
    row = Appeal(
        server_id=server_id,
        user_id=user.id,
        reason=body.reason.strip(),
        status="pending",
    )
    db.add(row)
    await db.commit()
    return _out(row, user)


@router.get("/servers/{server_id}/appeals")
async def list_appeals(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    rows = list(
        (
            await db.scalars(
                select(Appeal)
                .where(Appeal.server_id == ctx.server.id)
                .order_by(Appeal.created_at.desc())
                .limit(200)
            )
        ).all()
    )
    users = {
        user.id: user
        for user in (
            await db.scalars(select(User).where(User.id.in_([row.user_id for row in rows] or [""])))
        ).all()
    }
    return {"items": [_out(row, users.get(row.user_id)) for row in rows]}


@router.patch("/servers/{server_id}/appeals/{appeal_id}")
async def review_appeal(
    server_id: str,
    appeal_id: str,
    body: AppealReview,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    appeal = await db.get(Appeal, appeal_id)
    if appeal is None or appeal.server_id != ctx.server.id:
        raise not_found("申诉")
    if appeal.status != "pending":
        raise ApiError(409, ErrorCode.CONFLICT, "申诉已处理", "status")
    appeal.status = body.status
    appeal.review_note = body.note.strip()
    appeal.reviewed_by = ctx.user.id
    appeal.reviewed_at = utcnow()
    if body.status == "approved":
        await db.execute(
            delete(Ban).where(Ban.server_id == ctx.server.id, Ban.user_id == appeal.user_id)
        )
    notifications.create(
        db,
        appeal.user_id,
        "appeal",
        "server",
        ctx.server.id,
        title="申诉已通过" if body.status == "approved" else "申诉被拒绝",
        body=body.note.strip() or f"服务器：{ctx.server.name}",
        actor_id=ctx.user.id,
    )
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_MEMBER,
        f"{'通过' if body.status == 'approved' else '拒绝'}了申诉 / {appeal.user_id}",
    )
    await db.commit()
    user = await db.get(User, appeal.user_id)
    return _out(appeal, user)

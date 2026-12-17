"""成员、角色、权限矩阵、频道覆盖与封禁。"""

from datetime import UTC, datetime, timedelta

from fastapi import APIRouter, Depends, Query, Response, status
from sqlalchemy import delete, func, select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import aliased

from app.db import get_db, utcnow
from app.deps import ChannelContext, ServerContext, channel_context, current_user, server_context
from app.errors import ApiError, ErrorCode, forbidden, not_found
from app.ids import new_id
from app.models import (
    Ban,
    Channel,
    ChannelOverride,
    MemberNote,
    MemberRole,
    PermissionChange,
    PermissionGrant,
    PermissionTemplate,
    Role,
    Server,
    ServerMember,
    User,
)
from app.realtime import outbox
from app.realtime.events import Event
from app.schemas.guild_admin import (
    BanIn,
    BatchOverridesIn,
    MemberNoteIn,
    MemberNotePruneIn,
    MemberPatch,
    MemberTimeoutIn,
    PermissionMatrixIn,
    RoleAssignIn,
    RoleBulkAssignIn,
    RoleCreate,
    RoleOrderIn,
    RolePatch,
)
from app.services import audit, guild_admin
from app.services.permissions import (
    ALL_PERMISSIONS,
    assert_can_act,
    effective_permissions,
    effective_permissions_with_overrides,
)

router = APIRouter(tags=["members"])


def _role_out(role: Role) -> dict:
    return {
        "id": role.id,
        "server_id": role.server_id,
        "name": role.name,
        "color": role.color,
        "icon": role.icon,
        "position": role.position,
        "is_everyone": role.is_everyone,
    }


def _member_event(server_id: str, user_id: str) -> dict:
    return {"server_id": server_id, "user_id": user_id}


async def _member_out(db: AsyncSession, server_id: str, user_id: str, owner_id: str) -> dict:
    payload = await guild_admin.members_payload(db, server_id, owner_id)
    found = next((m for m in payload if m["user_id"] == user_id), None)
    if found is None:
        raise not_found("成员")
    return found


async def _grant_snapshot(
    db: AsyncSession, server_id: str, role_ids: set[str]
) -> dict[tuple[str, str], str]:
    if not role_ids:
        return {}
    rows = (
        await db.scalars(
            select(PermissionGrant).where(
                PermissionGrant.server_id == server_id,
                PermissionGrant.role_id.in_(role_ids),
            )
        )
    ).all()
    return {(row.role_id, row.permission): row.state for row in rows}


async def _override_snapshot(
    db: AsyncSession, channel_id: str, role_ids: set[str]
) -> dict[tuple[str, str], str]:
    if not role_ids:
        return {}
    rows = (
        await db.scalars(
            select(ChannelOverride).where(
                ChannelOverride.channel_id == channel_id,
                ChannelOverride.role_id.in_(role_ids),
            )
        )
    ).all()
    return {(row.role_id, row.permission): row.state for row in rows}


def _record_permission_change(
    db: AsyncSession,
    server_id: str,
    actor_id: str,
    scope: str,
    channel_id: str | None,
    before: dict[tuple[str, str], str],
    after: dict[tuple[str, str], str],
) -> None:
    changes = []
    for role_id, permission in set(before) | set(after):
        previous = before.get((role_id, permission), "inherit")
        current = after.get((role_id, permission), "inherit")
        if previous != current:
            changes.append(
                {
                    "role_id": role_id,
                    "permission": permission,
                    "before": previous,
                    "after": current,
                }
            )
    if changes:
        db.add(
            PermissionChange(
                id=new_id(),
                server_id=server_id,
                actor_id=actor_id,
                scope=scope,
                channel_id=channel_id,
                changes=changes,
            )
        )


async def _role_scope(
    db: AsyncSession, role_id: str, user: User
) -> tuple[Role, Server, set[str]]:
    role = await guild_admin.get_role(db, role_id)
    server = await db.get(Server, role.server_id)
    if server is None:
        raise not_found("服务器")
    member = await db.get(ServerMember, (server.id, user.id))
    if member is None:
        raise not_found("角色")
    perms = await effective_permissions(db, server.id, user.id, None)
    return role, server, perms


# ---------------------------------------------------------------------------
# 成员
# ---------------------------------------------------------------------------


@router.get("/servers/{server_id}/members")
async def list_members(ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)) -> list[dict]:
    return await guild_admin.members_payload(db, ctx.server.id, ctx.server.owner_id)


def _member_note_out(note: MemberNote, author: User, can_delete: bool) -> dict:
    return {
        "id": note.id,
        "content": note.content,
        "created_at": note.created_at.isoformat().replace("+00:00", "Z"),
        "author": {
            "id": author.id,
            "name": author.display_name,
            "color": author.avatar_color,
            "bot": author.is_bot,
        },
        "archived": note.archived,
        "can_delete": can_delete,
    }


def _filter_note_scope(query, archived: str):
    if archived == "active":
        return query.where(MemberNote.archived.is_(False))
    if archived == "archived":
        return query.where(MemberNote.archived.is_(True))
    return query


async def _get_target_note(
    db: AsyncSession, server_id: str, user_id: str, note_id: str
) -> MemberNote:
    note = await db.get(MemberNote, note_id)
    if (
        note is None
        or note.server_id != server_id
        or note.target_id != user_id
    ):
        raise not_found("审核备注")
    return note


@router.get("/servers/{server_id}/members/{user_id}/notes")
async def list_member_notes(
    server_id: str,
    user_id: str,
    author_id: str | None = Query(default=None),
    days: int | None = Query(default=None, ge=1, le=3650),
    archived: str = Query(default="active", pattern="^(active|archived|all)$"),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    ctx.require("KICK_MEMBERS")
    await guild_admin.get_member(db, server_id, user_id)
    query = select(MemberNote, User).join(User, User.id == MemberNote.author_id).where(
        MemberNote.server_id == server_id,
        MemberNote.target_id == user_id,
    )
    if author_id:
        query = query.where(MemberNote.author_id == author_id)
    if days is not None:
        query = query.where(MemberNote.created_at >= utcnow() - timedelta(days=days))
    query = _filter_note_scope(query, archived)
    rows = (
        await db.execute(
            query.order_by(MemberNote.created_at.desc(), MemberNote.id.desc())
        )
    ).all()
    can_manage = "MANAGE_SERVER" in ctx.perms
    return [
        _member_note_out(note, author, note.author_id == ctx.user.id or can_manage)
        for note, author in rows
    ]


@router.post(
    "/servers/{server_id}/members/{user_id}/notes",
    status_code=status.HTTP_201_CREATED,
)
async def create_member_note(
    server_id: str,
    user_id: str,
    body: MemberNoteIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("KICK_MEMBERS")
    await guild_admin.get_member(db, server_id, user_id)
    content = body.content.strip()
    if not content:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "备注不能为空", field="content")
    note = MemberNote(
        server_id=server_id,
        target_id=user_id,
        author_id=ctx.user.id,
        content=content,
    )
    db.add(note)
    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_MEMBER,
        f"添加成员审核备注 / {user_id}",
        target=user_id,
    )
    await db.commit()
    await db.refresh(note)
    return _member_note_out(note, ctx.user, True)


@router.post("/servers/{server_id}/member-notes/prune")
async def prune_member_notes(
    server_id: str,
    body: MemberNotePruneIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    cutoff = utcnow() - timedelta(days=body.days)
    result = await db.execute(
        delete(MemberNote).where(
            MemberNote.server_id == server_id,
            MemberNote.created_at < cutoff,
        )
    )
    deleted = int(result.rowcount or 0)
    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_MEMBER,
        f"清理了 {deleted} 条旧审核备注（早于 {body.days} 天）",
    )
    await db.commit()
    return {"deleted": deleted}


@router.get("/servers/{server_id}/member-notes")
async def list_server_member_notes(
    server_id: str,
    author_id: str | None = Query(default=None),
    days: int | None = Query(default=None, ge=1, le=3650),
    archived: str = Query(default="active", pattern="^(active|archived|all)$"),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    ctx.require("KICK_MEMBERS")
    target_user = aliased(User)
    query = (
        select(MemberNote, User, target_user)
        .join(User, User.id == MemberNote.author_id)
        .join(target_user, target_user.id == MemberNote.target_id)
        .where(MemberNote.server_id == server_id)
    )
    if author_id:
        query = query.where(MemberNote.author_id == author_id)
    if days is not None:
        query = query.where(MemberNote.created_at >= utcnow() - timedelta(days=days))
    query = _filter_note_scope(query, archived)
    rows = (
        await db.execute(
            query.order_by(
                target_user.display_name,
                MemberNote.created_at.desc(),
                MemberNote.id.desc(),
            ).limit(5000)
        )
    ).all()
    return [
        {
            "id": note.id,
            "content": note.content,
            "created_at": note.created_at.isoformat().replace("+00:00", "Z"),
            "archived": note.archived,
            "target": {"id": target.id, "name": target.display_name},
            "author": {"id": author.id, "name": author.display_name},
        }
        for note, author, target in rows
    ]


@router.get("/servers/{server_id}/member-notes/export")
async def export_server_member_notes(
    server_id: str,
    author_id: str | None = Query(default=None),
    days: int | None = Query(default=None, ge=1, le=3650),
    archived: str = Query(default="active", pattern="^(active|archived|all)$"),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> Response:
    ctx.require("KICK_MEMBERS")
    target_user = aliased(User)
    query = (
        select(MemberNote, User, target_user)
        .join(User, User.id == MemberNote.author_id)
        .join(target_user, target_user.id == MemberNote.target_id)
        .where(MemberNote.server_id == server_id)
    )
    if author_id:
        query = query.where(MemberNote.author_id == author_id)
    if days is not None:
        query = query.where(MemberNote.created_at >= utcnow() - timedelta(days=days))
    query = _filter_note_scope(query, archived)
    rows = (
        await db.execute(
            query.order_by(
                target_user.display_name,
                MemberNote.created_at.desc(),
                MemberNote.id.desc(),
            ).limit(5000)
        )
    ).all()
    lines = ["target_id,target_name,created_at,author,content"]
    for note, author, target in rows:
        lines.append(
            ",".join(
                [
                    _csv_cell(target.id),
                    _csv_cell(target.display_name),
                    _csv_cell(guild_admin.iso(note.created_at) or ""),
                    _csv_cell(author.display_name),
                    _csv_cell(note.content),
                ]
            )
        )
    body = "\r\n".join(lines) + "\r\n"
    return Response(
        content=body,
        media_type="text/csv; charset=utf-8",
        headers={
            "Content-Disposition": f'attachment; filename="member-notes-{server_id}.csv"'
        },
    )


@router.get("/servers/{server_id}/members/{user_id}/notes/export")
async def export_member_notes(
    server_id: str,
    user_id: str,
    author_id: str | None = Query(default=None),
    days: int | None = Query(default=None, ge=1, le=3650),
    archived: str = Query(default="active", pattern="^(active|archived|all)$"),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> Response:
    ctx.require("KICK_MEMBERS")
    await guild_admin.get_member(db, server_id, user_id)
    query = select(MemberNote, User).join(User, User.id == MemberNote.author_id).where(
        MemberNote.server_id == server_id,
        MemberNote.target_id == user_id,
    )
    if author_id:
        query = query.where(MemberNote.author_id == author_id)
    if days is not None:
        query = query.where(MemberNote.created_at >= utcnow() - timedelta(days=days))
    query = _filter_note_scope(query, archived)
    rows = (
        await db.execute(
            query.order_by(MemberNote.created_at.desc(), MemberNote.id.desc())
        )
    ).all()
    lines = ["created_at,author,content"]
    for note, author in rows:
        lines.append(
            ",".join(
                [
                    _csv_cell(guild_admin.iso(note.created_at) or ""),
                    _csv_cell(author.display_name),
                    _csv_cell(note.content),
                ]
            )
        )
    body = "\r\n".join(lines) + "\r\n"
    return Response(
        content=body,
        media_type="text/csv; charset=utf-8",
        headers={
            "Content-Disposition": f'attachment; filename="member-notes-{user_id}.csv"'
        },
    )


@router.post("/servers/{server_id}/members/{user_id}/notes/{note_id}/archive")
async def archive_member_note(
    server_id: str,
    user_id: str,
    note_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("KICK_MEMBERS")
    note = await _get_target_note(db, server_id, user_id, note_id)
    if note.author_id != ctx.user.id:
        ctx.require("MANAGE_SERVER")
    if not note.archived:
        note.archived = True
        audit.log(
            db,
            server_id,
            ctx.user.id,
            audit.KIND_MEMBER,
            f"归档成员审核备注 / {user_id}",
            target=user_id,
        )
        await db.commit()
    return {"id": note.id, "archived": note.archived}


@router.post("/servers/{server_id}/members/{user_id}/notes/{note_id}/restore")
async def restore_member_note(
    server_id: str,
    user_id: str,
    note_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("KICK_MEMBERS")
    note = await _get_target_note(db, server_id, user_id, note_id)
    if note.author_id != ctx.user.id:
        ctx.require("MANAGE_SERVER")
    if note.archived:
        note.archived = False
        audit.log(
            db,
            server_id,
            ctx.user.id,
            audit.KIND_MEMBER,
            f"恢复成员审核备注 / {user_id}",
            target=user_id,
        )
        await db.commit()
    return {"id": note.id, "archived": note.archived}


@router.delete(
    "/servers/{server_id}/members/{user_id}/notes/{note_id}",
    status_code=status.HTTP_204_NO_CONTENT,
)
async def delete_member_note(
    server_id: str,
    user_id: str,
    note_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("KICK_MEMBERS")
    note = await db.get(MemberNote, note_id)
    if (
        note is None
        or note.server_id != server_id
        or note.target_id != user_id
    ):
        raise not_found("审核备注")
    if note.author_id != ctx.user.id:
        ctx.require("MANAGE_SERVER")
    await db.delete(note)
    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_MEMBER,
        f"删除成员审核备注 / {user_id}",
        target=user_id,
    )
    await db.commit()


@router.patch("/servers/{server_id}/members/{user_id}")
async def patch_member(
    server_id: str,
    user_id: str,
    body: MemberPatch,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if user_id != ctx.user.id:
        ctx.require("MANAGE_SERVER")
    member = await guild_admin.get_member(db, server_id, user_id)
    member.nickname = body.nickname.strip()
    audit.log(db, server_id, ctx.user.id, audit.KIND_MEMBER, f"修改了成员昵称 / {user_id}", target=user_id)
    payload = await _member_out(db, server_id, user_id, ctx.server.owner_id)
    outbox.queue(db, "server", server_id, Event.MEMBER_UPDATE, payload)
    await db.commit()
    return payload


@router.patch("/servers/{server_id}/members/{user_id}/timeout")
async def timeout_member(
    server_id: str,
    user_id: str,
    body: MemberTimeoutIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("KICK_MEMBERS")
    target = await guild_admin.get_member(db, server_id, user_id)
    if user_id == ctx.server.owner_id:
        raise forbidden("KICK_MEMBERS")
    actor_top = await guild_admin.member_top_position(
        db, server_id, ctx.user.id, ctx.server.owner_id
    )
    target_top = await guild_admin.member_top_position(
        db, server_id, user_id, ctx.server.owner_id
    )
    assert_can_act(actor_top, target_top, "禁言")
    if body.minutes in (None, 0):
        target.timeout_until = None
        target.timeout_reason = ""
        target.timeout_by = None
        detail = "解除了成员禁言"
    else:
        target.timeout_until = datetime.now(UTC) + timedelta(minutes=body.minutes)
        target.timeout_reason = body.reason.strip()
        target.timeout_by = ctx.user.id
        detail = f"禁言成员 {body.minutes} 分钟"
    audit.log(db, server_id, ctx.user.id, audit.KIND_MEMBER, f"{detail} / {user_id}", target=user_id)
    payload = await _member_out(db, server_id, user_id, ctx.server.owner_id)
    outbox.queue(db, "server", server_id, Event.MEMBER_UPDATE, payload)
    await db.commit()
    return payload


@router.delete("/servers/{server_id}/members/{user_id}")
async def kick_member(
    server_id: str,
    user_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("KICK_MEMBERS")
    target = await guild_admin.get_member(db, server_id, user_id)
    if user_id == ctx.server.owner_id:
        raise forbidden("KICK_MEMBERS")
    actor_top = await guild_admin.member_top_position(db, server_id, ctx.user.id, ctx.server.owner_id)
    target_top = await guild_admin.member_top_position(db, server_id, user_id, ctx.server.owner_id)
    assert_can_act(actor_top, target_top, "移出")

    await db.delete(target)
    await db.execute(delete(MemberRole).where(MemberRole.server_id == server_id, MemberRole.user_id == user_id))
    ctx.server.member_count = max(0, ctx.server.member_count - 1)
    audit.log(db, server_id, ctx.user.id, audit.KIND_MEMBER, f"移出了成员 / {user_id}", target=user_id)
    outbox.queue(db, "server", server_id, Event.MEMBER_LEAVE, _member_event(server_id, user_id))
    await db.commit()
    return {"removed": True, "user_id": user_id}


# ---------------------------------------------------------------------------
# 角色
# ---------------------------------------------------------------------------


@router.get("/servers/{server_id}/roles")
async def list_roles(ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)) -> list[dict]:
    rows = (
        await db.scalars(
            select(Role).where(Role.server_id == ctx.server.id).order_by(Role.position.desc(), Role.created_at)
        )
    ).all()
    return [_role_out(role) for role in rows]


@router.post("/servers/{server_id}/roles", status_code=201)
async def create_role(
    body: RoleCreate,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_ROLES")
    max_position = await db.scalar(
        select(func.max(Role.position)).where(Role.server_id == ctx.server.id)
    ) or 0
    position = body.position if body.position is not None else int(max_position) + 1
    actor_top = await guild_admin.member_top_position(db, ctx.server.id, ctx.user.id, ctx.server.owner_id)
    if position >= actor_top:
        raise ApiError(403, ErrorCode.FORBIDDEN, "不能创建不低于自己最高角色的角色", field="position")

    role = Role(
        server_id=ctx.server.id,
        name=body.name.strip(),
        color=body.color,
        icon=(body.icon or "").strip(),
        position=position,
        is_everyone=False,
    )
    db.add(role)
    await db.flush()
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_ROLE, f"创建了角色 / {role.name}", target=role.id)
    payload = _role_out(role)
    outbox.queue(db, "server", ctx.server.id, Event.ROLE_CREATE, payload)
    await db.commit()
    return payload


@router.put("/servers/{server_id}/roles/{role_id}/members")
async def bulk_assign_role(
    server_id: str,
    role_id: str,
    body: RoleBulkAssignIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """批量给成员授予或移除一个角色。"""
    ctx.require("MANAGE_ROLES")
    role = await guild_admin.get_role(db, role_id)
    if role.server_id != ctx.server.id:
        raise not_found("角色")
    actor_top = await guild_admin.member_top_position(
        db, ctx.server.id, ctx.user.id, ctx.server.owner_id
    )
    guild_admin.assert_role_manageable(actor_top, role)
    user_ids = list(dict.fromkeys(body.user_ids))
    members = list(
        (
            await db.scalars(
                select(ServerMember).where(
                    ServerMember.server_id == ctx.server.id,
                    ServerMember.user_id.in_(user_ids),
                )
            )
        ).all()
    )
    if len(members) != len(user_ids):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "存在非服务器成员", "user_ids")
    updated = 0
    for member in members:
        existing = await db.get(MemberRole, (ctx.server.id, member.user_id, role.id))
        if body.assigned and existing is None:
            db.add(
                MemberRole(
                    server_id=ctx.server.id,
                    user_id=member.user_id,
                    role_id=role.id,
                )
            )
            updated += 1
        elif not body.assigned and existing is not None:
            await db.delete(existing)
            updated += 1
    await db.flush()
    for member in members:
        payload = await _member_out(db, ctx.server.id, member.user_id, ctx.server.owner_id)
        outbox.queue(db, "server", ctx.server.id, Event.MEMBER_UPDATE, payload)
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_ROLE,
        f"{'批量授予' if body.assigned else '批量移除'}角色 / {role.name}",
        target=role.id,
    )
    await db.commit()
    return {"updated": updated, "assigned": body.assigned}


@router.put("/servers/{server_id}/roles/order")
async def reorder_roles(
    body: RoleOrderIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    """一次提交完整角色顺序；只重排严格低于操作者最高角色的部分。"""
    ctx.require("MANAGE_ROLES")
    roles = list(
        (await db.scalars(select(Role).where(Role.server_id == ctx.server.id))).all()
    )
    by_id = {role.id: role for role in roles}
    if len(set(body.role_ids)) != len(body.role_ids):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "角色顺序包含重复项", "role_ids")
    unknown = [role_id for role_id in body.role_ids if role_id not in by_id]
    if unknown:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "角色顺序包含无效角色", "role_ids")

    actor_top = await guild_admin.member_top_position(
        db, ctx.server.id, ctx.user.id, ctx.server.owner_id
    )
    movable = [role for role in roles if not role.is_everyone and role.position < actor_top]
    if not movable:
        raise ApiError(403, ErrorCode.FORBIDDEN, "没有可调整的角色", field="position")
    movable_ids = {role.id for role in movable}
    submitted = [role_id for role_id in body.role_ids if role_id in movable_ids]
    if set(submitted) != movable_ids:
        raise ApiError(
            400,
            ErrorCode.VALIDATION_ERROR,
            "必须包含全部可调整角色",
            "role_ids",
        )

    fixed_positions = [
        role.position
        for role in roles
        if not role.is_everyone and role.position >= actor_top
    ]
    start = (
        min(fixed_positions) - 1
        if fixed_positions
        else max(len(movable), max(role.position for role in movable))
    )
    if start < len(movable):
        raise ApiError(409, ErrorCode.CONFLICT, "角色位置空间不足，请先整理角色", "position")
    for index, role_id in enumerate(submitted):
        by_id[role_id].position = start - index
    await db.flush()
    updates = sorted(
        (role for role in roles if not role.is_everyone),
        key=lambda role: role.position,
        reverse=True,
    )
    for role in updates:
        outbox.queue(db, "server", ctx.server.id, Event.ROLE_UPDATE, _role_out(role))
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_ROLE, "调整了角色层级")
    await db.commit()
    return [_role_out(role) for role in updates]


@router.patch("/roles/{role_id}")
async def patch_role(
    role_id: str,
    body: RolePatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    role, server, perms = await _role_scope(db, role_id, user)
    if "MANAGE_ROLES" not in perms:
        raise forbidden("MANAGE_ROLES")
    actor_top = await guild_admin.member_top_position(db, server.id, user.id, server.owner_id)
    guild_admin.assert_role_manageable(actor_top, role)

    if body.position is not None:
        if role.is_everyone:
            raise ApiError(403, ErrorCode.FORBIDDEN, "@everyone 的位置固定为最低", field="position")
        if body.position >= actor_top:
            raise ApiError(403, ErrorCode.FORBIDDEN, "不能把角色移到不低于自己的位置", field="position")
        role.position = body.position
    if body.name is not None:
        if role.is_everyone:
            raise ApiError(403, ErrorCode.FORBIDDEN, "@everyone 不能改名", field="name")
        role.name = body.name.strip()
    if body.color is not None:
        role.color = body.color
    if body.icon is not None:
        role.icon = body.icon.strip()

    audit.log(db, server.id, user.id, audit.KIND_ROLE, f"更新了角色 / {role.name}", target=role.id)
    payload = _role_out(role)
    outbox.queue(db, "server", server.id, Event.ROLE_UPDATE, payload)
    await db.commit()
    return payload


@router.delete("/roles/{role_id}")
async def delete_role(
    role_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    role, server, perms = await _role_scope(db, role_id, user)
    if "MANAGE_ROLES" not in perms:
        raise forbidden("MANAGE_ROLES")
    if role.is_everyone:
        raise ApiError(409, ErrorCode.CONFLICT, "@everyone 不能删除", field="role_id")
    actor_top = await guild_admin.member_top_position(db, server.id, user.id, server.owner_id)
    guild_admin.assert_role_manageable(actor_top, role)

    await db.execute(delete(MemberRole).where(MemberRole.role_id == role.id))
    await db.execute(delete(PermissionGrant).where(PermissionGrant.role_id == role.id))
    await db.execute(delete(ChannelOverride).where(ChannelOverride.role_id == role.id))
    await db.delete(role)
    audit.log(db, server.id, user.id, audit.KIND_ROLE, f"删除了角色 / {role.name}", target=role.id)
    outbox.queue(db, "server", server.id, Event.ROLE_DELETE, {"id": role_id, "server_id": server.id})
    await db.commit()
    return {"deleted": True}


@router.put("/servers/{server_id}/members/{user_id}/roles/{role_id}")
async def assign_role(
    server_id: str,
    user_id: str,
    role_id: str,
    body: RoleAssignIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_ROLES")
    await guild_admin.get_member(db, server_id, user_id)
    role = await guild_admin.get_role(db, role_id)
    if role.server_id != server_id:
        raise not_found("角色")
    actor_top = await guild_admin.member_top_position(db, server_id, ctx.user.id, ctx.server.owner_id)
    guild_admin.assert_role_manageable(actor_top, role)

    existing = await db.get(MemberRole, (server_id, user_id, role_id))
    if body.assigned and existing is None:
        db.add(MemberRole(server_id=server_id, user_id=user_id, role_id=role_id))
    elif not body.assigned and existing is not None:
        await db.delete(existing)

    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_ROLE,
        f"{'授予' if body.assigned else '移除'}角色 / {role.name} → {user_id}",
        target=user_id,
    )
    payload = await _member_out(db, server_id, user_id, ctx.server.owner_id)
    outbox.queue(db, "server", server_id, Event.MEMBER_UPDATE, payload)
    await db.commit()
    return payload


# ---------------------------------------------------------------------------
# 权限矩阵与频道覆盖
# ---------------------------------------------------------------------------


@router.get("/channels/{channel_id}/members/{user_id}/permissions")
async def member_channel_permissions(
    channel_id: str,
    user_id: str,
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """管理员检查某成员在某频道的最终权限与来源角色。"""
    actor_perms = await effective_permissions(
        db, ctx.server.id, ctx.user.id, ctx.channel.id
    )
    if "MANAGE_CHANNELS" not in actor_perms and "MANAGE_ROLES" not in actor_perms:
        raise forbidden("MANAGE_CHANNELS")
    await guild_admin.get_member(db, ctx.server.id, user_id)
    role_rows = (
        await db.execute(
            select(Role)
            .join(MemberRole, MemberRole.role_id == Role.id)
            .where(
                MemberRole.server_id == ctx.server.id,
                MemberRole.user_id == user_id,
            )
            .order_by(Role.position.desc())
        )
    ).scalars().all()
    perms = await effective_permissions(db, ctx.server.id, user_id, ctx.channel.id)
    return {
        "user_id": user_id,
        "channel_id": ctx.channel.id,
        "is_owner": ctx.server.owner_id == user_id,
        "roles": [_role_out(role) for role in role_rows],
        "permissions": sorted(perms),
    }


@router.get("/servers/{server_id}/permissions")
async def get_permission_matrix(
    ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)
) -> dict:
    ctx.require("MANAGE_ROLES")
    rows = (
        await db.scalars(select(PermissionGrant).where(PermissionGrant.server_id == ctx.server.id))
    ).all()
    return {
        "permissions": list(ALL_PERMISSIONS),
        "items": [
            {"role_id": row.role_id, "permission": row.permission, "state": row.state} for row in rows
        ],
    }


@router.get("/servers/{server_id}/permissions/changes")
async def list_permission_changes(
    limit: int = Query(default=50, ge=1, le=200),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_ROLES")
    rows = list(
        (
            await db.scalars(
                select(PermissionChange)
                .where(PermissionChange.server_id == ctx.server.id)
                .order_by(PermissionChange.id.desc())
                .limit(limit)
            )
        ).all()
    )
    actors = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.actor_id for row in rows] or [""]))
            )
        ).all()
    }
    channels = {
        channel.id: channel.name
        for channel in (
            await db.scalars(
                select(Channel).where(
                    Channel.id.in_([row.channel_id for row in rows if row.channel_id] or [""])
                )
            )
        ).all()
    }
    return {
        "items": [
            {
                "id": row.id,
                "actor_id": row.actor_id,
                "actor_name": actors[row.actor_id].display_name
                if row.actor_id in actors
                else "已注销用户",
                "scope": row.scope,
                "channel_id": row.channel_id,
                "channel_name": channels.get(row.channel_id or "", ""),
                "changes": row.changes,
                "created_at": guild_admin.iso(row.created_at),
            }
            for row in rows
        ]
    }


def _csv_cell(value: str) -> str:
    if any(char in value for char in [",", '"', "\n", "\r"]):
        return '"' + value.replace('"', '""') + '"'
    return value


@router.get("/servers/{server_id}/permissions/changes.csv")
async def export_permission_changes(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> Response:
    ctx.require("MANAGE_ROLES")
    rows = list(
        (
            await db.scalars(
                select(PermissionChange)
                .where(PermissionChange.server_id == ctx.server.id)
                .order_by(PermissionChange.id.desc())
                .limit(500)
            )
        ).all()
    )
    actors = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.actor_id for row in rows] or [""]))
            )
        ).all()
    }
    channels = {
        channel.id: channel.name
        for channel in (
            await db.scalars(
                select(Channel).where(
                    Channel.id.in_([row.channel_id for row in rows if row.channel_id] or [""])
                )
            )
        ).all()
    }
    lines = ["created_at,actor,scope,channel,role_id,permission,before,after"]
    for row in rows:
        actor = actors.get(row.actor_id)
        actor_name = actor.display_name if actor else "已注销用户"
        channel_name = channels.get(row.channel_id or "", "")
        for change in row.changes or []:
            lines.append(
                ",".join(
                    [
                        _csv_cell(guild_admin.iso(row.created_at) or ""),
                        _csv_cell(actor_name),
                        _csv_cell(row.scope),
                        _csv_cell(channel_name),
                        _csv_cell(str(change.get("role_id", ""))),
                        _csv_cell(str(change.get("permission", ""))),
                        _csv_cell(str(change.get("before", ""))),
                        _csv_cell(str(change.get("after", ""))),
                    ]
                )
            )
    body = "\r\n".join(lines) + "\r\n"
    return Response(
        content=body,
        media_type="text/csv; charset=utf-8",
        headers={"Content-Disposition": 'attachment; filename="permission-changes.csv"'},
    )


async def _build_permission_template(db: AsyncSession, server_id: str) -> dict:
    roles = list(
        (
            await db.scalars(
                select(Role).where(Role.server_id == server_id).order_by(Role.position)
            )
        ).all()
    )
    role_ids = {role.id for role in roles}
    grants = (
        await db.scalars(
            select(PermissionGrant).where(
                PermissionGrant.server_id == server_id,
                PermissionGrant.role_id.in_(role_ids or {""}),
            )
        )
    ).all()
    by_role: dict[str, dict[str, str]] = {}
    for grant in grants:
        by_role.setdefault(grant.role_id, {})[grant.permission] = grant.state
    overrides = (
        await db.scalars(
            select(ChannelOverride).where(
                ChannelOverride.channel_id.in_(
                    select(Channel.id).where(Channel.server_id == server_id)
                ),
                ChannelOverride.role_id.in_(role_ids or {""}),
            )
        )
    ).all()
    channels = {
        channel.id: channel.name
        for channel in (
            await db.scalars(select(Channel).where(Channel.server_id == server_id))
        ).all()
    }
    role_names = {role.id: role.name for role in roles}
    return {
        "version": 1,
        "roles": [
            {
                "name": role.name,
                "is_everyone": role.is_everyone,
                "color": role.color,
                "icon": role.icon,
                "position": role.position,
                "permissions": by_role.get(role.id, {}),
            }
            for role in roles
        ],
        "channel_overrides": [
            {
                "channel_name": channels.get(row.channel_id, ""),
                "role_name": role_names.get(row.role_id, ""),
                "permission": row.permission,
                "state": row.state,
            }
            for row in overrides
            if row.channel_id in channels and row.role_id in role_names
        ],
    }


async def _apply_permission_template(
    db: AsyncSession, ctx: ServerContext, body: dict
) -> dict:
    ctx.require("MANAGE_ROLES")
    template_roles = body.get("roles")
    template_overrides = body.get("channel_overrides") or []
    if not isinstance(template_roles, list) or not template_roles:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "模板缺少 roles", "roles")
    if len(template_roles) > 50 or len(template_overrides) > 500:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "模板超出数量限制", "roles")
    roles = list(
        (await db.scalars(select(Role).where(Role.server_id == ctx.server.id))).all()
    )
    by_name = {role.name: role for role in roles}
    everyone = next((role for role in roles if role.is_everyone), None)
    actor_top = await guild_admin.member_top_position(
        db, ctx.server.id, ctx.user.id, ctx.server.owner_id
    )
    created = 0
    updated_roles: list[Role] = []
    assignments: list[tuple[dict, Role]] = []
    max_position = max((role.position for role in roles), default=0)
    for item in template_roles:
        if not isinstance(item, dict):
            continue
        name = str(item.get("name") or "").strip()[:32]
        is_everyone = bool(item.get("is_everyone"))
        role = everyone if is_everyone else by_name.get(name)
        if role is None:
            if not name:
                continue
            max_position += 1
            role = Role(
                id=new_id(),
                server_id=ctx.server.id,
                name=name,
                color=int(item.get("color") or 0x99AAB5),
                icon=str(item.get("icon") or "")[:32],
                position=min(max_position, max(1, actor_top - 1)),
                is_everyone=False,
            )
            db.add(role)
            await db.flush()
            created += 1
        else:
            guild_admin.assert_role_manageable(actor_top, role)
        updated_roles.append(role)
        assignments.append((item, role))
    role_ids = {role.id for role in updated_roles}
    before = await _grant_snapshot(db, ctx.server.id, role_ids)
    if role_ids:
        await db.execute(
            delete(PermissionGrant).where(
                PermissionGrant.server_id == ctx.server.id,
                PermissionGrant.role_id.in_(role_ids),
            )
        )
    for item, role in assignments:
        permissions = item.get("permissions") or {}
        if not isinstance(permissions, dict):
            continue
        for permission, state in permissions.items():
            if permission not in ALL_PERMISSIONS:
                raise ApiError(
                    400,
                    ErrorCode.VALIDATION_ERROR,
                    f"未知权限 {permission}",
                    "permissions",
                )
            if state not in ("allow", "deny"):
                continue
            db.add(
                PermissionGrant(
                    server_id=ctx.server.id,
                    role_id=role.id,
                    permission=permission,
                    state=state,
                )
            )
    await db.flush()
    _record_permission_change(
        db,
        ctx.server.id,
        ctx.user.id,
        "server",
        None,
        before,
        await _grant_snapshot(db, ctx.server.id, role_ids),
    )
    applied_overrides = 0
    if isinstance(template_overrides, list) and template_overrides:
        channels = {
            channel.name: channel
            for channel in (
                await db.scalars(
                    select(Channel).where(Channel.server_id == ctx.server.id)
                )
            ).all()
        }
        roles_by_name = {role.name: role for role in roles + updated_roles}
        grouped: dict[str, dict[str, list[tuple[str, str]]]] = {}
        for item in template_overrides:
            if not isinstance(item, dict):
                continue
            channel = channels.get(str(item.get("channel_name") or ""))
            role = roles_by_name.get(str(item.get("role_name") or ""))
            permission = str(item.get("permission") or "")
            state = str(item.get("state") or "")
            if channel is None or role is None or permission not in ALL_PERMISSIONS:
                continue
            if state not in ("allow", "deny"):
                continue
            grouped.setdefault(channel.id, {}).setdefault(role.id, []).append(
                (permission, state)
            )
        for channel_id, role_map in grouped.items():
            before_channel = await _override_snapshot(db, channel_id, set(role_map))
            for role_id, values in role_map.items():
                for permission, state in values:
                    await db.execute(
                        delete(ChannelOverride).where(
                            ChannelOverride.channel_id == channel_id,
                            ChannelOverride.role_id == role_id,
                            ChannelOverride.permission == permission,
                        )
                    )
                    db.add(
                        ChannelOverride(
                            channel_id=channel_id,
                            role_id=role_id,
                            permission=permission,
                            state=state,
                        )
                    )
                    applied_overrides += 1
            await db.flush()
            _record_permission_change(
                db,
                ctx.server.id,
                ctx.user.id,
                "channel",
                channel_id,
                before_channel,
                await _override_snapshot(db, channel_id, set(role_map)),
            )
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_ROLE,
        f"导入了权限模板 / 新建 {created} 个角色",
    )
    outbox.queue(
        db, "server", ctx.server.id, Event.PERMISSIONS_UPDATE, {"server_id": ctx.server.id}
    )
    await db.commit()
    return {
        "roles": len(updated_roles),
        "created_roles": created,
        "channel_overrides": applied_overrides,
    }


@router.get("/servers/{server_id}/permission-template")
async def export_permission_template(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_ROLES")
    return await _build_permission_template(db, ctx.server.id)


@router.post("/servers/{server_id}/permission-template")
async def import_permission_template(
    body: dict,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    return await _apply_permission_template(db, ctx, body)


@router.get("/servers/{server_id}/permission-templates")
async def list_permission_templates(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    ctx.require("MANAGE_ROLES")
    rows = list(
        (
            await db.scalars(
                select(PermissionTemplate)
                .where(PermissionTemplate.server_id == ctx.server.id)
                .order_by(PermissionTemplate.name, PermissionTemplate.version.desc())
            )
        ).all()
    )
    actors = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.created_by for row in rows] or [""]))
            )
        ).all()
    }
    return [
        {
            "id": row.id,
            "name": row.name,
            "version": row.version,
            "created_by": actors[row.created_by].display_name
            if row.created_by in actors
            else "已注销用户",
            "created_at": guild_admin.iso(row.created_at),
        }
        for row in rows
    ]


@router.post("/servers/{server_id}/permission-templates", status_code=201)
async def save_permission_template(
    body: dict,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_ROLES")
    name = str(body.get("name") or "").strip()[:64]
    if not name:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "模板名称不能为空", "name")
    template = body.get("template")
    if not isinstance(template, dict):
        template = await _build_permission_template(db, ctx.server.id)
    latest = await db.scalar(
        select(func.max(PermissionTemplate.version)).where(
            PermissionTemplate.server_id == ctx.server.id,
            PermissionTemplate.name == name,
        )
    )
    row = PermissionTemplate(
        id=new_id(),
        server_id=ctx.server.id,
        name=name,
        version=int(latest or 0) + 1,
        template=template,
        created_by=ctx.user.id,
    )
    db.add(row)
    await db.commit()
    return {
        "id": row.id,
        "name": row.name,
        "version": row.version,
        "created_at": guild_admin.iso(row.created_at),
    }


@router.post("/permission-templates/{template_id}/apply")
async def apply_permission_template(
    template_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    row = await db.get(PermissionTemplate, template_id)
    if row is None:
        raise not_found("权限模板")
    server = await db.get(Server, row.server_id)
    if server is None or await db.get(ServerMember, (server.id, user.id)) is None:
        raise not_found("权限模板")
    perms = await effective_permissions(db, server.id, user.id)
    if "MANAGE_ROLES" not in perms:
        raise forbidden("MANAGE_ROLES")
    from app.deps import ServerContext

    ctx = ServerContext(
        server=server,
        member=await guild_admin.get_member(db, server.id, user.id),
        perms=perms,
        user=user,
    )
    return await _apply_permission_template(db, ctx, row.template)


@router.get("/permission-templates/{template_id}/diff")
async def diff_permission_template(
    template_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    row = await db.get(PermissionTemplate, template_id)
    if row is None:
        raise not_found("权限模板")
    if await db.get(ServerMember, (row.server_id, user.id)) is None:
        raise not_found("权限模板")
    perms = await effective_permissions(db, row.server_id, user.id)
    if "MANAGE_ROLES" not in perms:
        raise forbidden("MANAGE_ROLES")
    before = row.template or {}
    after = await _build_permission_template(db, row.server_id)
    before_roles = {
        (item.get("is_everyone") and "@everyone" or str(item.get("name") or "")): item
        for item in before.get("roles", [])
    }
    after_roles = {
        (item.get("is_everyone") and "@everyone" or str(item.get("name") or "")): item
        for item in after.get("roles", [])
    }
    role_names = set(before_roles) | set(after_roles)
    permission_changes = []
    for role_name in sorted(role_names):
        old = (before_roles.get(role_name) or {}).get("permissions") or {}
        new = (after_roles.get(role_name) or {}).get("permissions") or {}
        for permission in sorted(set(old) | set(new)):
            previous = old.get(permission, "inherit")
            current = new.get(permission, "inherit")
            if previous != current:
                permission_changes.append(
                    {
                        "role_name": role_name,
                        "permission": permission,
                        "before": previous,
                        "after": current,
                    }
                )
    before_overrides = {
        (
            str(item.get("channel_name") or ""),
            str(item.get("role_name") or ""),
            str(item.get("permission") or ""),
        ): str(item.get("state") or "")
        for item in before.get("channel_overrides", [])
    }
    after_overrides = {
        (
            str(item.get("channel_name") or ""),
            str(item.get("role_name") or ""),
            str(item.get("permission") or ""),
        ): str(item.get("state") or "")
        for item in after.get("channel_overrides", [])
    }
    override_changes = []
    for key in sorted(set(before_overrides) | set(after_overrides)):
        previous = before_overrides.get(key, "inherit")
        current = after_overrides.get(key, "inherit")
        if previous != current:
            override_changes.append(
                {
                    "channel_name": key[0],
                    "role_name": key[1],
                    "permission": key[2],
                    "before": previous,
                    "after": current,
                }
            )
    return {
        "template_name": row.name,
        "version": row.version,
        "roles_added": sorted(set(after_roles) - set(before_roles)),
        "roles_removed": sorted(set(before_roles) - set(after_roles)),
        "permission_changes": permission_changes[:200],
        "override_changes": override_changes[:200],
    }


@router.delete("/permission-templates/{template_id}", status_code=204)
async def delete_permission_template(
    template_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    row = await db.get(PermissionTemplate, template_id)
    if row is None:
        raise not_found("权限模板")
    if await db.get(ServerMember, (row.server_id, user.id)) is None:
        raise not_found("权限模板")
    perms = await effective_permissions(db, row.server_id, user.id)
    if "MANAGE_ROLES" not in perms:
        raise forbidden("MANAGE_ROLES")
    await db.delete(row)
    await db.commit()


@router.put("/servers/{server_id}/permissions")
async def write_permission_matrix(
    body: PermissionMatrixIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_ROLES")
    actor_top = await guild_admin.member_top_position(db, ctx.server.id, ctx.user.id, ctx.server.owner_id)
    roles = {
        role.id: role
        for role in (
            await db.scalars(select(Role).where(Role.server_id == ctx.server.id))
        ).all()
    }
    for item in body.items:
        if item.permission not in ALL_PERMISSIONS:
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, f"未知权限 {item.permission}", "permission")
        role = roles.get(item.role_id)
        if role is None:
            raise not_found("角色")
        guild_admin.assert_role_manageable(actor_top, role)

    role_ids = {item.role_id for item in body.items}
    before = await _grant_snapshot(db, ctx.server.id, role_ids)
    if role_ids:
        await db.execute(
            delete(PermissionGrant).where(
                PermissionGrant.server_id == ctx.server.id, PermissionGrant.role_id.in_(role_ids)
            )
        )
    for item in body.items:
        if item.state != "inherit":
            db.add(
                PermissionGrant(
                    server_id=ctx.server.id,
                    role_id=item.role_id,
                    permission=item.permission,
                    state=item.state,
                )
            )
    await db.flush()
    _record_permission_change(
        db,
        ctx.server.id,
        ctx.user.id,
        "server",
        None,
        before,
        await _grant_snapshot(db, ctx.server.id, role_ids),
    )
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_ROLE, "更新了权限矩阵")
    outbox.queue(db, "server", ctx.server.id, Event.PERMISSIONS_UPDATE, {"server_id": ctx.server.id})
    await db.commit()
    return {"updated": len(body.items)}


@router.get("/channels/{channel_id}/overrides")
async def get_channel_overrides(
    ctx: ChannelContext = Depends(channel_context), db: AsyncSession = Depends(get_db)
) -> dict:
    rows = list(
        (await db.scalars(select(ChannelOverride).where(ChannelOverride.channel_id == ctx.channel.id))).all()
    )
    return {
        "channel_id": ctx.channel.id,
        "items": [
            {"role_id": row.role_id, "permission": row.permission, "state": row.state} for row in rows
        ],
    }


@router.post("/servers/{server_id}/overrides/batch")
async def batch_channel_overrides(
    body: BatchOverridesIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """把一组权限覆盖批量应用到多个频道。"""
    ctx.require("MANAGE_CHANNELS")
    channels = list(
        (
            await db.scalars(
                select(Channel).where(
                    Channel.server_id == ctx.server.id,
                    Channel.id.in_(body.channel_ids),
                )
            )
        ).all()
    )
    if len(channels) != len(set(body.channel_ids)):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "存在无效频道", "channel_ids")
    for channel in channels:
        perms = await effective_permissions(db, ctx.server.id, ctx.user.id, channel.id)
        if "MANAGE_CHANNELS" not in perms:
            raise forbidden("MANAGE_CHANNELS")
    roles = {
        role.id: role
        for role in (
            await db.scalars(select(Role).where(Role.server_id == ctx.server.id))
        ).all()
    }
    actor_top = await guild_admin.member_top_position(
        db, ctx.server.id, ctx.user.id, ctx.server.owner_id
    )
    for item in body.items:
        if item.permission not in ALL_PERMISSIONS:
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, f"未知权限 {item.permission}", "permission")
        role = roles.get(item.role_id)
        if role is None:
            raise not_found("角色")
        guild_admin.assert_role_manageable(actor_top, role)
    role_ids = {item.role_id for item in body.items}
    before_by_channel = {
        channel.id: await _override_snapshot(db, channel.id, role_ids)
        for channel in channels
    }
    for channel in channels:
        for item in body.items:
            await db.execute(
                delete(ChannelOverride).where(
                    ChannelOverride.channel_id == channel.id,
                    ChannelOverride.role_id == item.role_id,
                    ChannelOverride.permission == item.permission,
                )
            )
            if item.state != "inherit":
                db.add(
                    ChannelOverride(
                        channel_id=channel.id,
                        role_id=item.role_id,
                        permission=item.permission,
                        state=item.state,
                    )
                )
    await db.flush()
    for channel in channels:
        _record_permission_change(
            db,
            ctx.server.id,
            ctx.user.id,
            "channel",
            channel.id,
            before_by_channel[channel.id],
            await _override_snapshot(db, channel.id, role_ids),
        )
    outbox.queue(
        db,
        "server",
        ctx.server.id,
        Event.PERMISSIONS_UPDATE,
        {"server_id": ctx.server.id},
    )
    await db.commit()
    return {"channels": len(channels), "items": len(body.items)}


@router.post("/channels/{channel_id}/overrides/preview")
async def preview_channel_overrides(
    body: PermissionMatrixIn,
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """预览拟议频道覆盖对目标角色成员的影响。"""
    ctx.require("MANAGE_CHANNELS")
    roles = {
        role.id: role
        for role in (
            await db.scalars(select(Role).where(Role.server_id == ctx.server.id))
        ).all()
    }
    actor_top = await guild_admin.member_top_position(
        db, ctx.server.id, ctx.user.id, ctx.server.owner_id
    )
    proposed: list[ChannelOverride] = []
    permissions: list[str] = []
    for item in body.items:
        if item.permission not in ALL_PERMISSIONS:
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, f"未知权限 {item.permission}", "permission")
        role = roles.get(item.role_id)
        if role is None:
            raise not_found("角色")
        guild_admin.assert_role_manageable(actor_top, role)
        proposed.append(
            ChannelOverride(
                channel_id=ctx.channel.id,
                role_id=item.role_id,
                permission=item.permission,
                state=item.state,
            )
        )
        permissions.append(item.permission)
    role_ids = {item.role_id for item in body.items}
    user_ids = list(
        (
            await db.scalars(
                select(MemberRole.user_id)
                .where(
                    MemberRole.server_id == ctx.server.id,
                    MemberRole.role_id.in_(role_ids),
                )
                .distinct()
                .limit(100)
            )
        ).all()
    )
    users = (
        {
            user.id: user
            for user in (await db.scalars(select(User).where(User.id.in_(user_ids)))).all()
        }
        if user_ids
        else {}
    )
    items: list[dict] = []
    for user_id in user_ids:
        before = await effective_permissions(db, ctx.server.id, user_id, ctx.channel.id)
        after = await effective_permissions_with_overrides(
            db, ctx.server.id, user_id, ctx.channel.id, proposed
        )
        changes = [
            {
                "permission": permission,
                "before": permission in before,
                "after": permission in after,
            }
            for permission in dict.fromkeys(permissions)
            if (permission in before) != (permission in after)
        ]
        if changes:
            user = users.get(user_id)
            items.append(
                {
                    "user_id": user_id,
                    "name": user.display_name if user else user_id,
                    "changes": changes,
                }
            )
    return {"items": items}


@router.put("/channels/{channel_id}/overrides")
async def write_channel_overrides(
    body: PermissionMatrixIn,
    ctx: ChannelContext = Depends(channel_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_CHANNELS")
    roles = {
        role.id: role
        for role in (
            await db.scalars(select(Role).where(Role.server_id == ctx.server.id))
        ).all()
    }
    actor_top = await guild_admin.member_top_position(db, ctx.server.id, ctx.user.id, ctx.server.owner_id)
    for item in body.items:
        if item.permission not in ALL_PERMISSIONS:
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, f"未知权限 {item.permission}", "permission")
        role = roles.get(item.role_id)
        if role is None:
            raise not_found("角色")
        guild_admin.assert_role_manageable(actor_top, role)

    role_ids = {item.role_id for item in body.items}
    before = await _override_snapshot(db, ctx.channel.id, role_ids)
    for item in body.items:
        await db.execute(
            delete(ChannelOverride).where(
                ChannelOverride.channel_id == ctx.channel.id,
                ChannelOverride.role_id == item.role_id,
                ChannelOverride.permission == item.permission,
            )
        )
        if item.state != "inherit":
            db.add(
                ChannelOverride(
                    channel_id=ctx.channel.id,
                    role_id=item.role_id,
                    permission=item.permission,
                    state=item.state,
                )
            )
    await db.flush()
    _record_permission_change(
        db,
        ctx.server.id,
        ctx.user.id,
        "channel",
        ctx.channel.id,
        before,
        await _override_snapshot(db, ctx.channel.id, role_ids),
    )
    outbox.queue(db, "server", ctx.server.id, Event.PERMISSIONS_UPDATE, {"server_id": ctx.server.id})
    await db.commit()
    return {"updated": len(body.items)}


# ---------------------------------------------------------------------------
# 封禁
# ---------------------------------------------------------------------------


@router.get("/servers/{server_id}/bans")
async def list_bans(ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)) -> list[dict]:
    ctx.require("BAN_MEMBERS")
    rows = (
        await db.execute(
            select(Ban, User).join(User, User.id == Ban.user_id).where(Ban.server_id == ctx.server.id)
        )
    ).all()
    return [
        {
            "user_id": ban.user_id,
            "username": user.username,
            "tag": user.tag,
            "display_name": user.display_name,
            "reason": ban.reason,
            "banned_by": ban.banned_by,
            "created_at": guild_admin.iso(ban.created_at),
        }
        for ban, user in rows
    ]


@router.post("/servers/{server_id}/bans", status_code=201)
async def create_ban(
    body: BanIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("BAN_MEMBERS")
    if body.user_id == ctx.server.owner_id:
        raise forbidden("BAN_MEMBERS")
    target = await db.get(User, body.user_id)
    if target is None:
        raise not_found("用户")
    actor_top = await guild_admin.member_top_position(db, ctx.server.id, ctx.user.id, ctx.server.owner_id)
    target_top = await guild_admin.member_top_position(db, ctx.server.id, body.user_id, ctx.server.owner_id)
    assert_can_act(actor_top, target_top, "封禁")

    existing = await db.get(Ban, (ctx.server.id, body.user_id))
    if existing is None:
        db.add(
            Ban(
                server_id=ctx.server.id,
                user_id=body.user_id,
                reason=body.reason.strip(),
                banned_by=ctx.user.id,
            )
        )
    else:
        existing.reason = body.reason.strip()
        existing.banned_by = ctx.user.id

    member = await db.get(ServerMember, (ctx.server.id, body.user_id))
    if member is not None:
        await db.delete(member)
        await db.execute(
            delete(MemberRole).where(MemberRole.server_id == ctx.server.id, MemberRole.user_id == body.user_id)
        )
        ctx.server.member_count = max(0, ctx.server.member_count - 1)
    deleted = await guild_admin.soft_delete_recent_messages(
        db, ctx.server.id, body.user_id, body.delete_days
    )
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_MEMBER, f"封禁了成员 / {target.username}", target=body.user_id)
    outbox.queue(db, "server", ctx.server.id, Event.MEMBER_LEAVE, _member_event(ctx.server.id, body.user_id))
    await db.commit()
    return {
        "user_id": body.user_id,
        "reason": body.reason,
        "delete_days": body.delete_days,
        "messages_deleted": deleted,
        "created_at": guild_admin.iso(datetime.now(UTC)),
    }


@router.delete("/servers/{server_id}/bans/{user_id}")
async def remove_ban(
    server_id: str,
    user_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("BAN_MEMBERS")
    ban = await db.get(Ban, (server_id, user_id))
    if ban is not None:
        await db.delete(ban)
        audit.log(db, server_id, ctx.user.id, audit.KIND_MEMBER, f"撤销封禁 / {user_id}", target=user_id)
        await db.commit()
    return {"user_id": user_id, "banned": False}

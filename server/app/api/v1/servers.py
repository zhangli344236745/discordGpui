import hashlib
import secrets
from datetime import UTC, datetime, timedelta

from fastapi import APIRouter, Depends, Query, Response, status
from sqlalchemy import String, cast, func, or_, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db, utcnow
from app.deps import ServerContext, current_user, platform_admin, server_context
from app.errors import ApiError, ErrorCode, bad_request, conflict, not_found
from app.ids import new_code, new_id
from app.models import (
    Attachment,
    Category,
    Channel,
    Invite,
    InviteUse,
    JoinRequest,
    MemberEvent,
    MemberRole,
    Message,
    PermissionGrant,
    Role,
    Server,
    ServerMember,
    ServerOncallShift,
    ServerTemplate,
    TemplateReport,
    TemplateUse,
    User,
    WelcomeAccept,
    WelcomeRecommended,
    WelcomeRule,
    WelcomeScreen,
)
from app.realtime.bus import bus
from app.realtime.events import Event
from app.schemas.guild import (
    DiscoverPreviewChannelIn,
    DiscoverReviewIn,
    JoinApplyIn,
    JoinRequestBatchIn,
    JoinRequestReject,
    SelfRoleToggle,
    ServerCreate,
    ServerIconIn,
    ServerOut,
    ServerPatch,
    ServerTemplateApplyIn,
    ServerTemplateCreate,
    ServerTemplateOut,
    TemplateReportIn,
)
from app.schemas.guild_admin import OncallIn, OncallShiftIn
from app.services import audit, guild_admin, member_events, member_join, notifications
from app.services import oncall as oncall_service
from app.services import storage as storage_service
from app.services.permissions import BASE_PERMISSIONS
from app.services.templates import Template, get_template, list_templates

router = APIRouter(prefix="/servers", tags=["servers"])
discover_router = APIRouter(prefix="/discover", tags=["discover"])
template_router = APIRouter(prefix="/templates", tags=["templates"])


def _template_out(row: ServerTemplate, with_preview: bool = False) -> dict:
    structure = row.structure or {}
    categories = structure.get("categories") or []
    channels = sum(len(category.get("channels") or []) for category in categories)
    payload = {
        "id": row.id,
        "code": row.code,
        "name": row.name,
        "description": row.description,
        "usage_count": row.usage_count,
        "categories": len(categories),
        "channels": channels,
        "created_at": row.created_at.isoformat().replace("+00:00", "Z"),
        "taken_down": row.taken_down,
    }
    if with_preview:
        payload["preview"] = [
            {
                "name": str(category.get("name") or "分类"),
                "channels": [
                    {
                        "name": str(channel.get("name") or "频道"),
                        "kind": str(channel.get("kind") or "text"),
                    }
                    for channel in (category.get("channels") or [])
                ],
            }
            for category in categories
        ]
    return payload


async def _apply_structure(db: AsyncSession, server_id: str, structure: dict) -> None:
    """按模板结构铺分类与频道；未知频道类型回落为文字频道。"""
    allowed = {"text", "voice", "forum", "stage"}
    for cat_pos, category_spec in enumerate(structure.get("categories") or []):
        cat_name = str(category_spec.get("name") or "分类").strip()[:100] or "分类"
        category = Category(
            id=new_id(), server_id=server_id, name=cat_name, position=cat_pos
        )
        db.add(category)
        await db.flush()
        for ch_pos, channel_spec in enumerate(category_spec.get("channels") or []):
            kind = str(channel_spec.get("kind") or "text")
            if kind not in allowed:
                kind = "text"
            ch_name = str(channel_spec.get("name") or "频道").strip()[:100] or "频道"
            db.add(
                Channel(
                    id=new_id(),
                    server_id=server_id,
                    category_id=category.id,
                    name=ch_name,
                    kind=kind,
                    topic=str(channel_spec.get("topic") or "")[:1024],
                    position=ch_pos,
                )
            )


async def _default_layout(db: AsyncSession, server_id: str, template: Template | None) -> list[str]:
    """铺分类与频道，返回推荐频道 id（按模板 recommended 名称匹配）。"""
    created: dict[str, str] = {}
    if template is None:
        specs = [
            ("文字频道", [("一般", "text", "")]),
            ("语音频道", [("大厅", "voice", "")]),
        ]
    else:
        specs = [(cat.name, [(ch.name, ch.kind, ch.topic) for ch in cat.channels]) for cat in template.categories]

    for cat_pos, (cat_name, channels) in enumerate(specs):
        category = Category(id=new_id(), server_id=server_id, name=cat_name, position=cat_pos)
        db.add(category)
        await db.flush()  # 频道要引用 category.id，先落库
        for ch_pos, (ch_name, kind, topic) in enumerate(channels):
            channel = Channel(
                id=new_id(),
                server_id=server_id,
                category_id=category.id,
                name=ch_name,
                kind=kind,
                topic=topic,
                position=ch_pos,
            )
            db.add(channel)
            created.setdefault(ch_name, channel.id)

    if template is None:
        return []
    return [created[name] for name in template.recommended if name in created]


async def _provision_welcome(
    db: AsyncSession, server_id: str, template: Template | None, recommended: list[str]
) -> None:
    if template is None:
        db.add(
            WelcomeScreen(
                server_id=server_id,
                headline="欢迎加入",
                description="先看看规则，再去推荐的频道打个招呼。",
                require_rules=True,
            )
        )
        db.add(WelcomeRule(server_id=server_id, position=1, title="友善交流", body="对事不对人。"))
        db.add(WelcomeRule(server_id=server_id, position=2, title="不要刷屏", body="把内容发到对的频道。"))
        return

    db.add(
        WelcomeScreen(
            server_id=server_id,
            headline=template.headline,
            description=template.description,
            require_rules=True,
        )
    )
    for i, (title, body) in enumerate(template.rules, start=1):
        db.add(WelcomeRule(server_id=server_id, position=i, title=title, body=body))
    for ch_id in recommended:
        db.add(WelcomeRecommended(server_id=server_id, channel_id=ch_id))


@router.get("", response_model=list[ServerOut])
async def my_servers(db: AsyncSession = Depends(get_db), user: User = Depends(current_user)) -> list[ServerOut]:
    rows = (
        await db.scalars(
            select(Server)
            .join(ServerMember, ServerMember.server_id == Server.id)
            .where(ServerMember.user_id == user.id)
            .order_by(Server.position, Server.id)
        )
    ).all()
    return [ServerOut.model_validate(s) for s in rows]


@router.post("", response_model=ServerOut, status_code=status.HTTP_201_CREATED)
async def create_server(
    body: ServerCreate, db: AsyncSession = Depends(get_db), user: User = Depends(current_user)
) -> ServerOut:
    custom_template = None
    if body.template_code:
        custom_template = await db.scalar(
            select(ServerTemplate).where(
                ServerTemplate.code == body.template_code.strip().lower()
            )
        )
        if custom_template is None or custom_template.taken_down:
            raise not_found("服务器模板")
    template = None if custom_template is not None else get_template(body.template_key)
    name = body.name.strip() or (
        custom_template.name
        if custom_template is not None
        else (template.name if template else "未命名服务器")
    )

    dup = await db.scalar(
        select(Server.id)
        .join(ServerMember, ServerMember.server_id == Server.id)
        .where(ServerMember.user_id == user.id, func.lower(Server.name) == name.lower())
    )
    if dup is not None:
        raise conflict("你已经有一个同名服务器", "name")

    position = await db.scalar(select(func.count()).select_from(ServerMember).where(ServerMember.user_id == user.id))
    server = Server(
        id=new_id(),
        name=name,
        icon_color=body.icon_color,
        description=(
            custom_template.description
            if custom_template is not None
            else (template.description if template else "")
        ),
        owner_id=user.id,
        is_public=body.is_public,
        category="other",
        template_key=template.key if template else None,
        member_count=1,
        position=int(position or 0),
    )
    db.add(server)
    await db.flush()  # 先把 servers 行写下去，后面 categories/channels 的外键才能过

    everyone = Role(
        id=new_id(),
        server_id=server.id,
        name="@everyone",
        color=0x99AAB5,
        position=0,
        is_everyone=True,
    )
    db.add(everyone)
    await db.flush()
    for perm in BASE_PERMISSIONS:
        db.add(PermissionGrant(server_id=server.id, role_id=everyone.id, permission=perm, state="allow"))

    db.add(ServerMember(server_id=server.id, user_id=user.id, nickname=""))
    db.add(MemberRole(server_id=server.id, user_id=user.id, role_id=everyone.id))
    member_events.record(db, server.id, user.id, "join", "create")

    if custom_template is not None:
        await _apply_structure(db, server.id, custom_template.structure or {})
        await _provision_welcome(db, server.id, None, [])
        custom_template.usage_count += 1
        db.add(
            TemplateUse(
                template_id=custom_template.id,
                user_id=user.id,
                server_id=server.id,
                kind="create",
            )
        )
    else:
        recommended = await _default_layout(db, server.id, template)
        await _provision_welcome(db, server.id, template, recommended)

    detail = f"创建了服务器 / {name}"
    if custom_template is not None:
        detail += f"（模板：{custom_template.name} / {custom_template.code}）"
    elif template:
        detail += f"（模板：{template.name}）"
    audit.log(db, server.id, user.id, audit.KIND_SERVER, detail)
    await db.commit()
    await db.refresh(server)

    payload = {"server": ServerOut.model_validate(server).model_dump()}
    await bus.to_user(user.id, Event.SERVER_UPDATE, payload)
    return ServerOut.model_validate(server)


@router.post("/{server_id}/template", response_model=ServerTemplateOut, status_code=201)
async def save_server_template(
    server_id: str,
    body: ServerTemplateCreate,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> ServerTemplateOut:
    ctx.require("MANAGE_SERVER")
    categories = list(
        (
            await db.scalars(
                select(Category)
                .where(Category.server_id == server_id)
                .order_by(Category.position)
            )
        ).all()
    )
    channels = list(
        (
            await db.scalars(
                select(Channel)
                .where(Channel.server_id == server_id)
                .order_by(Channel.position)
            )
        ).all()
    )
    structure = {
        "categories": [
            {
                "name": category.name,
                "channels": [
                    {"name": channel.name, "kind": channel.kind, "topic": channel.topic or ""}
                    for channel in channels
                    if channel.category_id == category.id
                ],
            }
            for category in categories
        ]
    }
    orphans = [channel for channel in channels if channel.category_id is None]
    if orphans:
        structure["categories"].append(
            {
                "name": "未分类",
                "channels": [
                    {"name": channel.name, "kind": channel.kind, "topic": channel.topic or ""}
                    for channel in orphans
                ],
            }
        )
    code = new_code(10)
    while await db.scalar(
        select(ServerTemplate.id).where(ServerTemplate.code == code)
    ) is not None:
        code = new_code(10)
    row = ServerTemplate(
        code=code,
        name=(body.name.strip() or ctx.server.name)[:100],
        description=body.description.strip()[:500],
        creator_id=ctx.user.id,
        source_server_id=ctx.server.id,
        structure=structure,
        usage_count=0,
    )
    db.add(row)
    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"保存了服务器模板 / {row.name}",
    )
    await db.commit()
    await db.refresh(row)
    return ServerTemplateOut(**_template_out(row))


@router.get("/{server_id}/templates/stats")
async def server_template_stats(
    server_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    templates = list(
        (
            await db.scalars(
                select(ServerTemplate).where(
                    ServerTemplate.source_server_id == server_id
                )
            )
        ).all()
    )
    template_ids = [template.id for template in templates]
    rows = []
    if template_ids:
        rows = (
            await db.execute(
                select(TemplateUse, User)
                .join(User, User.id == TemplateUse.user_id)
                .where(TemplateUse.template_id.in_(template_ids))
            )
        ).all()
    cutoff = utcnow() - timedelta(days=30)
    today = utcnow().date()
    daily_dates = [today - timedelta(days=offset) for offset in range(13, -1, -1)]
    daily = {day: 0 for day in daily_dates}
    per_template: dict[str, list] = {template.id: [] for template in templates}
    kind_totals = {"create": 0, "apply": 0}
    user_counts: dict[str, int] = {}
    user_names: dict[str, str] = {}
    for use, user in rows:
        created = use.created_at
        if created.tzinfo is None:
            created = created.replace(tzinfo=UTC)
        recent = created >= cutoff
        per_template[use.template_id].append((created, recent, use.kind))
        day = created.astimezone(UTC).date()
        if day in daily:
            daily[day] += 1
        if use.kind in kind_totals:
            kind_totals[use.kind] += 1
        user_counts[user.id] = user_counts.get(user.id, 0) + 1
        user_names[user.id] = user.display_name

    items = []
    total_uses = 0
    recent_uses = 0
    for template in templates:
        uses = per_template[template.id]
        total = len(uses)
        recent = sum(1 for _, is_recent, _ in uses if is_recent)
        last_used = max((created for created, _, _ in uses), default=None)
        total_uses += total
        recent_uses += recent
        items.append(
            {
                "id": template.id,
                "code": template.code,
                "name": template.name,
                "total_uses": total,
                "uses_30d": recent,
                "last_used_at": last_used.isoformat().replace("+00:00", "Z")
                if last_used is not None
                else None,
            }
        )
    top_users = [
        {"id": user_id, "name": user_names.get(user_id, "已注销用户"), "count": count}
        for user_id, count in sorted(
            user_counts.items(), key=lambda item: (-item[1], user_names.get(item[0], ""))
        )[:5]
    ]
    return {
        "total_uses": total_uses,
        "uses_30d": recent_uses,
        "by_kind": kind_totals,
        "top_users": top_users,
        "daily": [{"date": day.isoformat(), "count": count} for day, count in daily.items()],
        "templates": items,
    }


@router.get("/{server_id}/templates", response_model=list[ServerTemplateOut])
async def list_server_templates(
    server_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    ctx.require("MANAGE_SERVER")
    rows = (
        await db.scalars(
            select(ServerTemplate)
            .where(ServerTemplate.source_server_id == server_id)
            .order_by(ServerTemplate.created_at.desc())
        )
    ).all()
    return [_template_out(row) for row in rows]


@router.post("/{server_id}/templates/apply")
async def apply_server_template(
    server_id: str,
    body: ServerTemplateApplyIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    template = await db.get(ServerTemplate, body.template_id)
    if template is None:
        raise not_found("服务器模板")
    structure = template.structure or {}
    categories = list(
        (
            await db.scalars(
                select(Category).where(Category.server_id == server_id)
            )
        ).all()
    )
    channels = list(
        (
            await db.scalars(
                select(Channel).where(Channel.server_id == server_id)
            )
        ).all()
    )
    by_category_name = {category.name.casefold(): category for category in categories}
    next_category_position = max(
        (category.position for category in categories), default=-1
    ) + 1
    created_categories = 0
    created_channels = 0
    skipped_channels = 0
    for category_spec in structure.get("categories") or []:
        name = str(category_spec.get("name") or "分类").strip()[:100] or "分类"
        category = by_category_name.get(name.casefold())
        if category is None:
            category = Category(
                id=new_id(),
                server_id=server_id,
                name=name,
                position=next_category_position,
            )
            next_category_position += 1
            db.add(category)
            await db.flush()
            by_category_name[name.casefold()] = category
            created_categories += 1
        existing = {
            channel.name.casefold()
            for channel in channels
            if channel.category_id == category.id
        }
        next_position = (
            max(
                (
                    channel.position
                    for channel in channels
                    if channel.category_id == category.id
                ),
                default=-1,
            )
            + 1
        )
        for channel_spec in category_spec.get("channels") or []:
            ch_name = str(channel_spec.get("name") or "频道").strip()[:100] or "频道"
            if ch_name.casefold() in existing:
                skipped_channels += 1
                continue
            kind = str(channel_spec.get("kind") or "text")
            if kind not in {"text", "voice", "forum", "stage"}:
                kind = "text"
            channel = Channel(
                id=new_id(),
                server_id=server_id,
                category_id=category.id,
                name=ch_name,
                kind=kind,
                topic=str(channel_spec.get("topic") or "")[:1024],
                position=next_position,
            )
            next_position += 1
            db.add(channel)
            channels.append(channel)
            existing.add(ch_name.casefold())
            created_channels += 1
    template.usage_count += 1
    db.add(
        TemplateUse(
            template_id=template.id,
            user_id=ctx.user.id,
            server_id=server_id,
            kind="apply",
        )
    )
    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"应用了服务器模板 / {template.name}",
    )
    await db.commit()
    payload = {
        "categories_created": created_categories,
        "channels_created": created_channels,
        "channels_skipped": skipped_channels,
    }
    await bus.to_server(
        server_id, Event.SERVER_UPDATE, {"server_id": server_id, "template": template.code}
    )
    return payload


@router.delete("/{server_id}/templates/{template_id}", status_code=204)
async def delete_server_template(
    server_id: str,
    template_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    row = await db.get(ServerTemplate, template_id)
    if row is None or row.source_server_id != server_id:
        raise not_found("服务器模板")
    await db.delete(row)
    audit.log(
        db,
        server_id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"删除了服务器模板 / {row.name}",
    )
    await db.commit()


@template_router.get("", response_model=list[ServerTemplateOut])
async def list_public_templates(
    q: str | None = Query(default=None, max_length=80),
    sort: str = Query(default="popular", pattern="^(popular|recent)$"),
    limit: int = Query(default=5, ge=1, le=50),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    query = select(ServerTemplate).where(ServerTemplate.taken_down.is_(False))
    if q and q.strip():
        pattern = f"%{q.strip()}%"
        query = query.where(
            or_(
                ServerTemplate.name.ilike(pattern),
                ServerTemplate.description.ilike(pattern),
            )
        )
    order = (
        (ServerTemplate.created_at.desc(),)
        if sort == "recent"
        else (ServerTemplate.usage_count.desc(), ServerTemplate.created_at.desc())
    )
    rows = (await db.scalars(query.order_by(*order).limit(limit))).all()
    return [_template_out(row) for row in rows]


@template_router.post("/{code}/report", status_code=201)
async def report_server_template(
    code: str,
    body: TemplateReportIn,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    template = await db.scalar(
        select(ServerTemplate).where(
            ServerTemplate.code == code.strip().lower(),
            ServerTemplate.taken_down.is_(False),
        )
    )
    if template is None:
        raise not_found("服务器模板")
    existing = await db.scalar(
        select(TemplateReport).where(
            TemplateReport.reporter_id == user.id,
            TemplateReport.template_id == template.id,
        )
    )
    if existing is not None:
        existing.reason = body.reason.strip()[:64]
        existing.detail = body.detail.strip()[:500]
        await db.commit()
        return {"id": existing.id, "merged": True}
    report = TemplateReport(
        template_id=template.id,
        reporter_id=user.id,
        reason=body.reason.strip()[:64],
        detail=body.detail.strip()[:500],
    )
    db.add(report)
    emails = {
        item.strip().lower()
        for item in settings.platform_admin_emails.split(",")
        if item.strip()
    }
    if emails:
        admins = (
            await db.scalars(select(User).where(func.lower(User.email).in_(emails)))
        ).all()
        for admin in admins:
            notifications.create(
                db,
                admin.id,
                "template_report",
                "template",
                template.id,
                title="模板举报",
                body=f"{template.name}：{body.reason.strip() or '未填写原因'}",
            )
    await db.commit()
    await db.refresh(report)
    return {"id": report.id, "merged": False}


@template_router.get("/{code}", response_model=ServerTemplateOut)
async def get_server_template(
    code: str, db: AsyncSession = Depends(get_db)
) -> ServerTemplateOut:
    row = await db.scalar(
        select(ServerTemplate).where(
            ServerTemplate.code == code.strip().lower(),
            ServerTemplate.taken_down.is_(False),
        )
    )
    if row is None:
        raise not_found("服务器模板")
    return ServerTemplateOut(**_template_out(row, with_preview=True))


@router.get("/{server_id}", response_model=ServerOut)
async def get_server(ctx: ServerContext = Depends(server_context)) -> ServerOut:
    return ServerOut.model_validate(ctx.server)


@router.patch("/{server_id}", response_model=ServerOut)
async def patch_server(
    body: ServerPatch,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> ServerOut:
    ctx.require("MANAGE_SERVER")
    if body.name is not None and body.name != ctx.server.name:
        old = ctx.server.name
        ctx.server.name = body.name.strip()
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            f"更新了服务器名称 / {old} → {ctx.server.name}",
        )
    if body.description is not None:
        ctx.server.description = body.description
        audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "更新了服务器简介")
    if body.icon_color is not None and body.icon_color != ctx.server.icon_color:
        ctx.server.icon_color = body.icon_color
        audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "更新了服务器颜色")
    if body.is_public is not None:
        ctx.server.is_public = body.is_public
    if body.category is not None:
        ctx.server.category = body.category.strip() or "other"
    if body.verification_level is not None:
        ctx.server.verification_level = body.verification_level
    if body.join_approval is not None:
        ctx.server.join_approval = body.join_approval
    if body.join_questions is not None:
        cleaned: list[str] = []
        for item in body.join_questions:
            text = item.strip()
            if not text or len(text) > 200:
                raise bad_request("每个入群问题需 1–200 个字符", "join_questions")
            cleaned.append(text)
        ctx.server.join_questions = cleaned
        ctx.server.join_question = cleaned[0] if cleaned else ""
    elif body.join_question is not None:
        question = body.join_question.strip()[:200]
        ctx.server.join_question = question
        ctx.server.join_questions = [question] if question else []
    if body.tags is not None:
        seen: list[str] = []
        for tag in body.tags:
            value = tag.strip()
            if value and value not in seen:
                seen.append(value)
        ctx.server.tags = seen[:5]
    if body.notify_level is not None:
        ctx.server.notify_level = body.notify_level
    if body.welcome_message_template is not None:
        ctx.server.welcome_message_template = body.welcome_message_template.strip()
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            "更新了入群欢迎语",
        )
    if "welcome_channel_id" in body.model_fields_set:
        if body.welcome_channel_id is None:
            ctx.server.welcome_channel_id = None
        else:
            channel = await db.get(Channel, body.welcome_channel_id)
            if (
                channel is None
                or channel.server_id != ctx.server.id
                or channel.kind != "text"
            ):
                raise not_found("文字频道")
            ctx.server.welcome_channel_id = channel.id
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            "更新了入群欢迎频道",
        )
    if body.join_role_ids is not None:
        seen: list[str] = []
        for role_id in body.join_role_ids:
            role = await db.get(Role, role_id)
            if role is None or role.server_id != ctx.server.id or role.is_everyone:
                raise not_found("角色")
            if role.id not in seen:
                seen.append(role.id)
        ctx.server.join_role_ids = seen
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            "更新了入群自动角色",
        )
    if body.self_role_ids is not None:
        seen: list[str] = []
        for role_id in body.self_role_ids:
            role = await db.get(Role, role_id)
            if role is None or role.server_id != ctx.server.id or role.is_everyone:
                raise not_found("角色")
            if role.id not in seen:
                seen.append(role.id)
        ctx.server.self_role_ids = seen
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            "更新了可自我分配角色",
        )
    if body.join_notify is not None:
        ctx.server.join_notify = body.join_notify
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            "开启新成员加入通知" if body.join_notify else "关闭新成员加入通知",
        )

    await db.commit()
    payload = {"server": ServerOut.model_validate(ctx.server).model_dump()}
    await bus.to_server(ctx.server.id, Event.SERVER_UPDATE, payload)
    return ServerOut.model_validate(ctx.server)


@router.delete("/{server_id}", status_code=status.HTTP_204_NO_CONTENT)
async def delete_server(ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)) -> None:
    if not ctx.is_owner:
        from app.errors import forbidden

        raise forbidden("MANAGE_SERVER")
    server_id = ctx.server.id
    await db.delete(ctx.server)
    await db.commit()
    await bus.to_server(server_id, Event.SERVER_UPDATE, {"server_id": server_id, "deleted": True})


@router.get("/{server_id}/self-roles")
async def list_self_roles(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    """成员可自行领取的角色及当前领取状态。"""
    role_ids = list(ctx.server.self_role_ids or [])
    roles = (
        await db.scalars(
            select(Role).where(Role.id.in_(role_ids or [""])).order_by(Role.position.desc())
        )
    ).all()
    assigned = set(
        (
            await db.scalars(
                select(MemberRole.role_id).where(
                    MemberRole.server_id == ctx.server.id,
                    MemberRole.user_id == ctx.user.id,
                )
            )
        ).all()
    )
    return [
        {
            "id": role.id,
            "name": role.name,
            "color": role.color,
            "assigned": role.id in assigned,
        }
        for role in roles
        if role.server_id == ctx.server.id and not role.is_everyone
    ]


@router.put("/{server_id}/self-roles/{role_id}")
async def toggle_self_role(
    role_id: str,
    body: SelfRoleToggle,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if role_id not in (ctx.server.self_role_ids or []):
        raise not_found("角色")
    role = await db.get(Role, role_id)
    if role is None or role.server_id != ctx.server.id:
        raise not_found("角色")
    existing = await db.get(MemberRole, (ctx.server.id, ctx.user.id, role.id))
    if body.assigned and existing is None:
        db.add(MemberRole(server_id=ctx.server.id, user_id=ctx.user.id, role_id=role.id))
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_ROLE,
            f"领取了自我角色 / {role.name}",
            target=role.id,
        )
    elif not body.assigned and existing is not None:
        await db.delete(existing)
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_ROLE,
            f"取消了自我角色 / {role.name}",
            target=role.id,
        )
    await db.commit()
    return {"id": role.id, "assigned": body.assigned}


@router.post("/{server_id}/leave", status_code=status.HTTP_204_NO_CONTENT)
async def leave_server(ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)) -> None:
    if ctx.is_owner:
        raise conflict("服务器所有者不能离开，请先转让或解散", "owner_id")
    await db.delete(ctx.member)
    ctx.server.member_count = max(0, ctx.server.member_count - 1)
    member_events.record(db, ctx.server.id, ctx.user.id, "leave", "leave")
    await db.commit()
    await bus.to_server(ctx.server.id, Event.MEMBER_LEAVE, {"server_id": ctx.server.id, "user_id": ctx.user.id})


@router.put("/{server_id}/order", status_code=status.HTTP_204_NO_CONTENT)
async def reorder_server(
    body: dict,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    position = int(body.get("position", 0))
    ctx.server.position = position
    await db.commit()


@router.post("/{server_id}/icon")
async def set_server_icon(
    body: ServerIconIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    attachment = await db.get(Attachment, body.attachment_id)
    if (
        attachment is None
        or not attachment.uploaded
        or attachment.owner_id != ctx.user.id
        or not attachment.mime.startswith("image/")
    ):
        raise not_found("图片附件")
    ctx.server.icon_url = storage_service.storage.url_for(attachment.storage_key)[:500]
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "更新了服务器图标")
    await db.commit()
    await bus.to_server(
        ctx.server.id,
        Event.SERVER_UPDATE,
        {"server": ServerOut.model_validate(ctx.server).model_dump()},
    )
    return {"icon_url": ctx.server.icon_url}


@router.post("/{server_id}/banner")
async def set_server_banner(
    body: ServerIconIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    attachment = await db.get(Attachment, body.attachment_id)
    if (
        attachment is None
        or not attachment.uploaded
        or attachment.owner_id != ctx.user.id
        or not attachment.mime.startswith("image/")
    ):
        raise not_found("图片附件")
    ctx.server.banner_url = storage_service.storage.url_for(attachment.storage_key)[:500]
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "更新了服务器横幅")
    await db.commit()
    await bus.to_server(
        ctx.server.id,
        Event.SERVER_UPDATE,
        {"server": ServerOut.model_validate(ctx.server).model_dump()},
    )
    return {"banner_url": ctx.server.banner_url}


@router.delete("/{server_id}/banner", status_code=status.HTTP_204_NO_CONTENT)
async def clear_server_banner(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    ctx.server.banner_url = ""
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "移除了服务器横幅")
    await db.commit()
    await bus.to_server(
        ctx.server.id,
        Event.SERVER_UPDATE,
        {"server": ServerOut.model_validate(ctx.server).model_dump()},
    )


@router.delete("/{server_id}/icon", status_code=status.HTTP_204_NO_CONTENT)
async def clear_server_icon(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    ctx.server.icon_url = ""
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "移除了服务器图标")
    await db.commit()
    await bus.to_server(
        ctx.server.id,
        Event.SERVER_UPDATE,
        {"server": ServerOut.model_validate(ctx.server).model_dump()},
    )


@router.get("/{server_id}/member-analytics")
async def member_analytics(
    days: int = Query(default=30, ge=1, le=90),
    source: str | None = Query(default=None, max_length=16),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    """成员加入/离开趋势与来源统计，可按加入来源钻取。"""
    ctx.require("MANAGE_SERVER")
    since = utcnow() - timedelta(days=days)
    stmt = select(MemberEvent).where(
        MemberEvent.server_id == ctx.server.id,
        MemberEvent.created_at >= since,
    )
    if source:
        stmt = stmt.where(
            MemberEvent.kind == "join",
            MemberEvent.source == source,
        )
    rows = list(
        (
            await db.scalars(stmt.order_by(MemberEvent.created_at))
        ).all()
    )
    joins = sum(1 for row in rows if row.kind == "join")
    leaves = sum(1 for row in rows if row.kind == "leave")
    daily: dict[str, dict[str, int]] = {}
    sources: dict[str, int] = {}
    for row in rows:
        key = row.created_at.date().isoformat()
        day = daily.setdefault(key, {"joins": 0, "leaves": 0})
        if row.kind == "join":
            day["joins"] += 1
            sources[row.source or "other"] = sources.get(row.source or "other", 0) + 1
        elif row.kind == "leave":
            day["leaves"] += 1
    return {
        "days": days,
        "totals": {"joins": joins, "leaves": leaves, "net": joins - leaves},
        "daily": [
            {"date": date, **value} for date, value in sorted(daily.items())
        ],
        "sources": [
            {"source": source, "count": count}
            for source, count in sorted(
                sources.items(), key=lambda item: (-item[1], item[0])
            )
        ],
    }


@router.get("/{server_id}/templates")
async def templates_for_server(ctx: ServerContext = Depends(server_context)) -> list[dict]:
    return list_templates()


@router.post("/{server_id}/templates/apply", status_code=status.HTTP_201_CREATED)
async def apply_template(
    body: dict,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    template = get_template(body.get("template_key"))
    if template is None:
        raise not_found("模板")

    recommended = await _default_layout(db, ctx.server.id, template)
    for model, column in (
        (WelcomeRule, WelcomeRule.server_id),
        (WelcomeRecommended, WelcomeRecommended.server_id),
        (WelcomeScreen, WelcomeScreen.server_id),
    ):
        existing = await db.scalar(select(model).where(column == ctx.server.id))
        if existing is not None:
            await db.delete(existing)
    await db.flush()
    await _provision_welcome(db, ctx.server.id, template, recommended)
    ctx.server.template_key = template.key
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, f"应用了模板 / {template.name}")
    await db.commit()
    return {"applied": template.key, "channels": template.channel_count}


@discover_router.get("/servers")
async def discover(
    q: str = "",
    category: str = "",
    tag: str = "",
    sort: str = "members",
    offset: int = Query(default=0, ge=0),
    limit: int = Query(default=20, le=50),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    stmt = select(Server).where(
        Server.is_public.is_(True), Server.discovery_status == "approved"
    )
    if q:
        stmt = stmt.where(func.lower(Server.name).contains(q.lower()))
    if category and category != "all":
        stmt = stmt.where(Server.category == category)
    if tag:
        stmt = stmt.where(
            or_(
                Server.category == tag,
                cast(Server.tags, String).contains(f'"{tag}"'),
            )
        )
    order = Server.created_at.desc() if sort == "new" else Server.member_count.desc()
    rows = (
        await db.scalars(stmt.order_by(order).offset(offset).limit(limit))
    ).all()

    joined = set((await db.scalars(select(ServerMember.server_id).where(ServerMember.user_id == user.id))).all())
    return [
        {
            **ServerOut.model_validate(s).model_dump(),
            "joined": s.id in joined,
        }
        for s in rows
    ]


@router.put("/{server_id}/discover/preview-channel")
async def set_preview_channel(
    body: DiscoverPreviewChannelIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    if body.channel_id:
        channel = await db.get(Channel, body.channel_id)
        if (
            channel is None
            or channel.server_id != ctx.server.id
            or channel.kind != "text"
        ):
            raise ApiError(
                400, ErrorCode.VALIDATION_ERROR, "试读频道必须是本服文本频道", "channel_id"
            )
    ctx.server.preview_channel_id = body.channel_id or None
    await db.commit()
    return ServerOut.model_validate(ctx.server).model_dump()


@discover_router.get("/servers/{server_id}")
async def discover_server_detail(
    server_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    server = await db.get(Server, server_id)
    if (
        server is None
        or not server.is_public
        or server.discovery_status != "approved"
    ):
        raise not_found("服务器")
    owner = await db.get(User, server.owner_id)
    categories = list(
        (
            await db.scalars(
                select(Category)
                .where(Category.server_id == server.id)
                .order_by(Category.position)
            )
        ).all()
    )
    channels = list(
        (
            await db.scalars(
                select(Channel)
                .where(Channel.server_id == server.id)
                .order_by(Channel.position)
            )
        ).all()
    )
    by_category: dict[str | None, list[dict]] = {}
    for channel in channels:
        by_category.setdefault(channel.category_id, []).append(
            {"name": channel.name, "kind": channel.kind}
        )
    welcome = await db.get(WelcomeScreen, server.id)
    rules = (
        await db.scalars(
            select(WelcomeRule)
            .where(WelcomeRule.server_id == server.id)
            .order_by(WelcomeRule.position)
        )
    ).all()
    joined = (
        await db.get(ServerMember, (server.id, user.id))
    ) is not None
    preview_channel = (
        await db.get(Channel, server.preview_channel_id)
        if server.preview_channel_id
        else None
    )
    preview_messages = []
    if (
        preview_channel is not None
        and preview_channel.server_id == server.id
        and preview_channel.kind == "text"
    ):
        message_rows = list(
            (
                await db.scalars(
                    select(Message)
                    .where(
                        Message.channel_id == preview_channel.id,
                        Message.deleted_at.is_(None),
                    )
                    .order_by(Message.id.desc())
                    .limit(10)
                )
            ).all()
        )
        authors = {
            author.id: author
            for author in (
                await db.scalars(
                    select(User).where(
                        User.id.in_([row.author_id for row in message_rows] or [""])
                    )
                )
            ).all()
        }
        for row in reversed(message_rows):
            author = authors.get(row.author_id)
            preview_messages.append(
                {
                    "id": row.id,
                    "content": row.content[:500],
                    "created_at": guild_admin.iso(row.created_at),
                    "author": {
                        "id": row.author_id,
                        "name": author.display_name if author else "已注销用户",
                        "color": author.avatar_color if author else 0x808080,
                        "bot": author.is_bot if author else False,
                    },
                }
            )
    member_rows = (
        await db.execute(
            select(ServerMember, User)
            .join(User, User.id == ServerMember.user_id)
            .where(ServerMember.server_id == server.id)
            .order_by(ServerMember.joined_at)
            .limit(8)
        )
    ).all()
    return {
        **ServerOut.model_validate(server).model_dump(),
        "owner_name": owner.display_name if owner else "",
        "joined": joined,
        "preview_channel": None
        if preview_channel is None
        else {"id": preview_channel.id, "name": preview_channel.name},
        "preview_messages": preview_messages,
        "members": [
            {
                "id": member.user_id,
                "name": member_user.display_name,
                "color": member_user.avatar_color,
                "bot": member_user.is_bot,
            }
            for member, member_user in member_rows
        ],
        "categories": [
            {
                "name": category.name,
                "channels": by_category.get(category.id, []),
            }
            for category in categories
        ],
        "uncategorized": by_category.get(None, []),
        "welcome": None
        if welcome is None
        else {
            "headline": welcome.headline,
            "description": welcome.description,
            "rules": [{"title": rule.title, "body": rule.body} for rule in rules],
        },
    }


@discover_router.get("/recommended")
async def discover_recommended(
    limit: int = Query(default=6, ge=1, le=20),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    joined_rows = list(
        (
            await db.execute(
                select(Server.category, Server.tags)
                .join(ServerMember, ServerMember.server_id == Server.id)
                .where(ServerMember.user_id == user.id)
            )
        ).all()
    )
    categories = {category for category, _ in joined_rows if category}
    tags = {tag for _, values in joined_rows for tag in (values or [])}
    joined_ids = set(
        (
            await db.scalars(
                select(ServerMember.server_id).where(ServerMember.user_id == user.id)
            )
        ).all()
    )
    candidates = list(
        (
            await db.scalars(
                select(Server)
                .where(
                    Server.is_public.is_(True),
                    Server.discovery_status == "approved",
                    Server.id.notin_(joined_ids or {""}),
                )
                .order_by(Server.member_count.desc())
                .limit(200)
            )
        ).all()
    )
    scored = []
    for server in candidates:
        score = min(30.0, server.member_count / 20)
        reason = "热门社区"
        if server.category in categories:
            score += 40
            reason = f"因为你常看「{server.category}」"
        overlap = tags & set(server.tags or [])
        if overlap:
            score += 12 * len(overlap)
            if reason == "热门社区":
                reason = f"与你加入的社区都关注「{next(iter(overlap))}」"
        scored.append((score, server, reason))
    scored.sort(key=lambda item: (-item[0], item[1].name.lower()))
    return [
        {
            **ServerOut.model_validate(server).model_dump(),
            "joined": False,
            "reason": reason,
        }
        for _, server, reason in scored[:limit]
    ]


async def _add_member_from_join(
    db: AsyncSession, server: Server, user: User, source: str
) -> bool:
    existing = await db.scalar(
        select(ServerMember).where(
            ServerMember.server_id == server.id, ServerMember.user_id == user.id
        )
    )
    if existing is not None:
        return False
    db.add(ServerMember(server_id=server.id, user_id=user.id, nickname=""))
    server.member_count += 1
    everyone = await db.scalar(
        select(Role).where(Role.server_id == server.id, Role.is_everyone.is_(True))
    )
    if everyone is not None:
        db.add(MemberRole(server_id=server.id, user_id=user.id, role_id=everyone.id))
    member_events.record(db, server.id, user.id, "join", source)
    await member_join.apply_join_roles(db, server, user)
    await member_join.send_welcome(db, server, user)
    return True


def _join_request_out(row: JoinRequest, user: User) -> dict:
    return {
        "id": row.id,
        "status": row.status,
        "created_at": row.created_at.isoformat().replace("+00:00", "Z"),
        "reject_reason": row.reject_reason,
        "question": row.question,
        "answer": row.answer,
        "questions": list(row.questions or ([row.question] if row.question else [])),
        "answers": list(row.answers or ([row.answer] if row.question else [])),
        "user": {
            "id": user.id,
            "name": user.display_name,
            "color": user.avatar_color,
        },
    }


@discover_router.post("/servers/{server_id}/join")
async def join_server(
    server_id: str,
    body: JoinApplyIn | None = None,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    server = await db.get(Server, server_id)
    if server is None or not server.is_public:
        raise not_found("服务器")
    if await guild_admin.is_banned(db, server_id, user.id):
        raise ApiError(
            403,
            ErrorCode.FORBIDDEN,
            "你已被该服务器封禁，无法通过发现页加入",
            "server_id",
        )

    member = await db.scalar(
        select(ServerMember).where(ServerMember.server_id == server_id, ServerMember.user_id == user.id)
    )
    if member is None and server.join_approval:
        questions = list(server.join_questions or [])
        if not questions and server.join_question:
            questions = [server.join_question]
        if body is not None and body.answers is not None:
            raw_answers = list(body.answers)
        elif body is not None and body.answer.strip():
            raw_answers = [body.answer.strip()]
        else:
            raw_answers = []
        answers = [
            (raw_answers[index].strip()[:500] if index < len(raw_answers) else "")
            for index in range(len(questions))
        ]
        question = questions[0] if questions else ""
        answer = answers[0] if answers else (body.answer.strip()[:500] if body else "")
        existing = await db.scalar(
            select(JoinRequest).where(
                JoinRequest.server_id == server_id, JoinRequest.user_id == user.id
            )
        )
        if existing is not None:
            remaining = guild_admin.join_request_cooldown_seconds(existing)
            if remaining > 0:
                hours = max(1, (remaining + 3599) // 3600)
                raise ApiError(
                    403,
                    ErrorCode.FORBIDDEN,
                    f"加入申请被拒绝后需等待冷却，约 {hours} 小时后再试",
                    "server_id",
                )
            if existing.status != "pending":
                existing.status = "pending"
                existing.invite_code = None
                existing.created_at = utcnow()
            existing.question = question
            existing.answer = answer
            existing.questions = questions
            existing.answers = answers
            await db.commit()
            return {"pending": True, "request_id": existing.id}
        row = JoinRequest(
            server_id=server_id,
            user_id=user.id,
            question=question,
            answer=answer,
            questions=questions,
            answers=answers,
        )
        db.add(row)
        await db.flush()
        notifications.create(
            db,
            server.owner_id,
            "join_request",
            "join_request",
            server_id,
            title="新的加入申请",
            body=f"{user.display_name} 申请加入服务器",
        )
        await db.commit()
        return {"pending": True, "request_id": row.id}

    if member is None:
        added = await _add_member_from_join(db, server, user, "discover")
        if added:
            await member_join.notify_owner(db, server, user, "通过发现页加入了服务器")
        await db.commit()
        await bus.to_server(server_id, Event.MEMBER_JOIN, {"server_id": server_id, "user_id": user.id})

    welcome = await db.get(WelcomeScreen, server_id)
    accepted = await db.get(WelcomeAccept, (server_id, user.id))
    rules = (
        await db.scalars(select(WelcomeRule).where(WelcomeRule.server_id == server_id).order_by(WelcomeRule.position))
    ).all()
    recommended = (
        await db.scalars(select(WelcomeRecommended.channel_id).where(WelcomeRecommended.server_id == server_id))
    ).all()

    return {
        "server": ServerOut.model_validate(server).model_dump(),
        "welcome": None
        if welcome is None
        else {
            "headline": welcome.headline,
            "description": welcome.description,
            "require_rules": welcome.require_rules,
            "rules": [{"title": r.title, "body": r.body} for r in rules],
            "recommended": list(recommended),
            "accepted": accepted is not None,
        },
    }


@router.get("/{server_id}/join-requests")
async def list_join_requests(
    server_id: str,
    status: str = Query(default="pending", max_length=16),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    ctx.require("MANAGE_SERVER")
    query = (
        select(JoinRequest, User)
        .join(User, User.id == JoinRequest.user_id)
        .where(JoinRequest.server_id == server_id)
    )
    if status:
        query = query.where(JoinRequest.status == status)
    rows = (
        await db.execute(query.order_by(JoinRequest.created_at.desc()).limit(200))
    ).all()
    return [_join_request_out(row, user) for row, user in rows]


async def _approve_pending_request(
    db: AsyncSession, server: Server, row: JoinRequest, actor_id: str
) -> tuple[User, bool]:
    applicant = await db.get(User, row.user_id)
    if applicant is None:
        raise not_found("用户")
    source = "approval"
    if row.invite_code:
        invite = await db.get(Invite, row.invite_code)
        if invite is not None:
            invite.uses += 1
            db.add(
                InviteUse(
                    invite_code=row.invite_code,
                    server_id=server.id,
                    user_id=applicant.id,
                    created_at=utcnow(),
                )
            )
            source = "invite"
            audit.log(
                db,
                server.id,
                actor_id,
                audit.KIND_MEMBER,
                "通过邀请加入了服务器（审批通过）",
            )
    added = await _add_member_from_join(db, server, applicant, source)
    row.status = "approved"
    row.decided_at = utcnow()
    row.reject_reason = ""
    notifications.create(
        db,
        applicant.id,
        "join_request",
        "server",
        server.id,
        title="加入申请已通过",
        body=f"你已加入 {server.name}",
    )
    return applicant, added


def _reject_pending_request(
    db: AsyncSession, server: Server, row: JoinRequest, reason: str
) -> None:
    reason = reason.strip()[:200]
    row.status = "rejected"
    row.reject_reason = reason
    row.decided_at = utcnow()
    body_text = f"你的加入申请未通过：{server.name}"
    if reason:
        body_text = f"{body_text}（原因：{reason}）"
    notifications.create(
        db,
        row.user_id,
        "join_request",
        "server",
        server.id,
        title="加入申请未通过",
        body=body_text,
    )


@router.get("/{server_id}/join-requests/page")
async def page_join_requests(
    server_id: str,
    status: str = Query(default="pending", max_length=16),
    before: str | None = Query(default=None, max_length=24),
    limit: int = Query(default=20, ge=1, le=50),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    total = int(
        await db.scalar(
            select(func.count())
            .select_from(JoinRequest)
            .where(
                JoinRequest.server_id == server_id,
                JoinRequest.status == status,
            )
        )
        or 0
    )
    query = (
        select(JoinRequest, User)
        .join(User, User.id == JoinRequest.user_id)
        .where(
            JoinRequest.server_id == server_id,
            JoinRequest.status == status,
        )
    )
    if before:
        query = query.where(JoinRequest.id < before)
    rows = (
        await db.execute(query.order_by(JoinRequest.id.desc()).limit(limit + 1))
    ).all()
    has_more = len(rows) > limit
    rows = rows[:limit]
    return {
        "items": [_join_request_out(row, user) for row, user in rows],
        "has_more": has_more,
        "total": total,
    }


@router.post("/{server_id}/join-requests/batch")
async def batch_join_requests(
    server_id: str,
    body: JoinRequestBatchIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    approved = 0
    rejected = 0
    skipped = 0
    joined: list[str] = []
    for request_id in body.request_ids:
        row = await db.get(JoinRequest, request_id)
        if row is None or row.server_id != server_id or row.status != "pending":
            skipped += 1
            continue
        if body.action == "approve":
            try:
                applicant, added = await _approve_pending_request(
                    db, ctx.server, row, ctx.user.id
                )
            except ApiError:
                skipped += 1
                continue
            approved += 1
            if added:
                joined.append(applicant.id)
        else:
            _reject_pending_request(db, ctx.server, row, body.reason)
            rejected += 1
    await db.commit()
    for user_id in joined:
        await bus.to_server(
            server_id,
            Event.MEMBER_JOIN,
            {"server_id": server_id, "user_id": user_id},
        )
    return {"approved": approved, "rejected": rejected, "skipped": skipped}


@router.post("/{server_id}/join-requests/{request_id}/approve")
async def approve_join_request(
    server_id: str,
    request_id: str,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    row = await db.get(JoinRequest, request_id)
    if row is None or row.server_id != server_id:
        raise not_found("加入申请")
    if row.status != "approved":
        applicant, added = await _approve_pending_request(
            db, ctx.server, row, ctx.user.id
        )
        await db.commit()
        if added:
            await bus.to_server(
                server_id,
                Event.MEMBER_JOIN,
                {"server_id": server_id, "user_id": applicant.id},
            )
    else:
        applicant = await db.get(User, row.user_id)
        if applicant is None:
            raise not_found("用户")
    await db.refresh(row)
    return _join_request_out(row, applicant)


@router.post("/{server_id}/join-requests/{request_id}/reject")
async def reject_join_request(
    server_id: str,
    request_id: str,
    body: JoinRequestReject | None = None,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    row = await db.get(JoinRequest, request_id)
    if row is None or row.server_id != server_id:
        raise not_found("加入申请")
    if row.status == "pending":
        reason = body.reason if body else ""
        _reject_pending_request(db, ctx.server, row, reason)
        await db.commit()
    applicant = await db.get(User, row.user_id)
    return _join_request_out(row, applicant) if applicant else {
        "id": row.id,
        "status": row.status,
        "created_at": row.created_at.isoformat().replace("+00:00", "Z"),
        "user": {"id": row.user_id, "name": "已注销用户", "color": 0x808080},
    }


@router.post("/{server_id}/discover/submit")
async def submit_discovery(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    if len(ctx.server.description.strip()) < 20:
        raise ApiError(
            400,
            ErrorCode.VALIDATION_ERROR,
            "上架简介至少 20 个字符，方便用户了解服务器",
            "description",
        )
    if ctx.server.discovery_status == "pending":
        raise conflict("服务器已在审核中")
    ctx.server.discovery_status = "pending"
    ctx.server.discovery_note = ""
    ctx.server.discovery_submitted_at = utcnow()
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "提交发现页审核")
    await db.commit()
    owner = await db.get(User, ctx.server.owner_id)
    return {
        **ServerOut.model_validate(ctx.server).model_dump(),
        "owner_name": owner.display_name if owner else "",
    }


@router.post("/{server_id}/discover/withdraw")
async def withdraw_discovery(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    ctx.server.discovery_status = "draft"
    ctx.server.discovery_note = ""
    ctx.server.is_public = False
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, "撤回发现页上架")
    await db.commit()
    return ServerOut.model_validate(ctx.server).model_dump()


@discover_router.get("/admin/servers")
async def admin_discover_queue(
    status_filter: str = Query(default="pending", alias="status"),
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    stmt = select(Server)
    if status_filter != "all":
        if status_filter not in {"pending", "approved", "rejected", "draft"}:
            raise ApiError(400, ErrorCode.VALIDATION_ERROR, "状态不合法", "status")
        stmt = stmt.where(Server.discovery_status == status_filter)
    rows = list(
        (
            await db.scalars(
                stmt.order_by(Server.discovery_submitted_at.desc()).limit(100)
            )
        ).all()
    )
    owners = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(
                    User.id.in_([row.owner_id for row in rows] or [""])
                )
            )
        ).all()
    }
    return [
        {
            **ServerOut.model_validate(row).model_dump(),
            "owner_name": owners[row.owner_id].display_name
            if row.owner_id in owners
            else "",
        }
        for row in rows
    ]


@discover_router.post("/admin/servers/{server_id}/review")
async def review_discovery(
    server_id: str,
    body: DiscoverReviewIn,
    reviewer: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> dict:
    server = await db.get(Server, server_id)
    if server is None:
        raise not_found("服务器")
    if server.discovery_status != "pending":
        raise conflict("服务器不在审核中")
    if body.decision == "reject" and len(body.note.strip()) < 2:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "拒绝时请填写原因", "note")
    approved = body.decision == "approve"
    server.discovery_status = "approved" if approved else "rejected"
    server.discovery_note = body.note.strip()
    server.discovery_reviewed_at = utcnow()
    server.discovery_reviewed_by = reviewer.id
    server.is_public = approved
    notifications.create(
        db,
        server.owner_id,
        "server_discovery",
        "server",
        server.id,
        title="服务器审核通过" if approved else "服务器审核未通过",
        body=(
            f"「{server.name}」已上架发现页。"
            if approved
            else f"「{server.name}」未通过：{server.discovery_note}"
        ),
    )
    await db.commit()
    owner = await db.get(User, server.owner_id)
    return {
        **ServerOut.model_validate(server).model_dump(),
        "owner_name": owner.display_name if owner else "",
    }


@router.get("/{server_id}/oncall")
async def get_oncall(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    user_id, note, source = await oncall_service.resolve(db, ctx.server)
    user = await db.get(User, user_id) if user_id else None
    shift = await oncall_service.current_shift(db, ctx.server.id)
    return {
        "user_id": user_id,
        "user_name": user.display_name if user else "",
        "note": note,
        "source": source,
        "shift_id": shift.id if shift else None,
        "shift_starts_at": guild_admin.iso(shift.starts_at) if shift else None,
        "shift_ends_at": guild_admin.iso(shift.ends_at) if shift else None,
    }


@router.put("/{server_id}/oncall")
async def set_oncall(
    body: OncallIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    if body.user_id:
        if await db.get(ServerMember, (ctx.server.id, body.user_id)) is None:
            raise ApiError(
                400, ErrorCode.VALIDATION_ERROR, "值班人必须是服务器成员", "user_id"
            )
    ctx.server.oncall_user_id = body.user_id or None
    ctx.server.oncall_note = body.note.strip()
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"更新值班联系人 / {body.user_id or '清空'}",
    )
    await db.commit()
    user = await db.get(User, body.user_id) if body.user_id else None
    return {
        "user_id": ctx.server.oncall_user_id,
        "user_name": user.display_name if user else "",
        "note": ctx.server.oncall_note,
    }


@router.get("/{server_id}/oncall/shifts")
async def list_oncall_shifts(
    days: int = Query(default=0, ge=0, le=90),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    ctx.require("MANAGE_SERVER")
    stmt = select(ServerOncallShift).where(
        ServerOncallShift.server_id == ctx.server.id
    )
    now = utcnow()
    if days > 0:
        stmt = stmt.where(
            ServerOncallShift.ends_at > now,
            ServerOncallShift.starts_at < now + timedelta(days=days),
        ).order_by(ServerOncallShift.starts_at.asc())
    else:
        stmt = stmt.order_by(ServerOncallShift.starts_at.desc())
    rows = list((await db.scalars(stmt.limit(100))).all())
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }
    return [
        {
            "id": row.id,
            "user_id": row.user_id,
            "user_name": users[row.user_id].display_name
            if row.user_id in users
            else "已注销用户",
            "starts_at": guild_admin.iso(row.starts_at),
            "ends_at": guild_admin.iso(row.ends_at),
            "note": row.note,
            "active": oncall_service.as_utc(row.starts_at)
            <= now
            < oncall_service.as_utc(row.ends_at),
        }
        for row in rows
    ]


def _csv_cell(value: str) -> str:
    if any(char in value for char in [",", '"', "\n", "\r"]):
        return '"' + value.replace('"', '""') + '"'
    return value


@router.get("/{server_id}/oncall/export.csv")
async def export_oncall_csv(
    days: int = Query(default=30, ge=1, le=90),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> Response:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift)
                .where(
                    ServerOncallShift.server_id == ctx.server.id,
                    ServerOncallShift.ends_at > now,
                    ServerOncallShift.starts_at < now + timedelta(days=days),
                )
                .order_by(ServerOncallShift.starts_at)
            )
        ).all()
    )
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }
    lines = ["date,start,end,user,note"]
    for row in rows:
        user = users.get(row.user_id)
        name = user.display_name if user else "已注销用户"
        start = oncall_service.as_utc(row.starts_at)
        end = oncall_service.as_utc(row.ends_at)
        lines.append(
            ",".join(
                [
                    _csv_cell(start.date().isoformat()),
                    _csv_cell(start.strftime("%H:%M")),
                    _csv_cell(end.strftime("%H:%M")),
                    _csv_cell(name),
                    _csv_cell(row.note),
                ]
            )
        )
    body = "\r\n".join(lines) + "\r\n"
    return Response(
        content=body,
        media_type="text/csv; charset=utf-8",
        headers={
            "Content-Disposition": 'attachment; filename="oncall.csv"',
            "Cache-Control": "no-store",
        },
    )


@router.get("/{server_id}/oncall/export")
async def export_oncall_shifts(
    days: int = Query(default=30, ge=1, le=90),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift)
                .where(
                    ServerOncallShift.server_id == ctx.server.id,
                    ServerOncallShift.ends_at > now,
                    ServerOncallShift.starts_at < now + timedelta(days=days),
                )
                .order_by(ServerOncallShift.starts_at)
            )
        ).all()
    )
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }
    return {
        "version": 1,
        "server_id": ctx.server.id,
        "server_name": ctx.server.name,
        "items": [
            {
                "id": row.id,
                "user_id": row.user_id,
                "user_name": users[row.user_id].display_name
                if row.user_id in users
                else "已注销用户",
                "starts_at": guild_admin.iso(row.starts_at),
                "ends_at": guild_admin.iso(row.ends_at),
                "note": row.note,
            }
            for row in rows
        ],
    }


@router.post("/{server_id}/oncall/feed-token")
async def create_oncall_feed_token(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    raw = secrets.token_urlsafe(24)
    ctx.server.oncall_feed_token_hash = hashlib.sha256(raw.encode()).hexdigest()
    await db.commit()
    url = f"{settings.app_base_url.rstrip('/')}/api/v1/oncall/{raw}.ics"
    return {"token": raw, "url": url}


@router.delete("/{server_id}/oncall/feed-token", status_code=204)
async def revoke_oncall_feed_token(
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> None:
    ctx.require("MANAGE_SERVER")
    ctx.server.oncall_feed_token_hash = None
    await db.commit()


@router.get("/{server_id}/oncall/health")
async def oncall_health(
    days: int = Query(default=7, ge=1, le=90),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    until = now + timedelta(days=days)
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift)
                .where(
                    ServerOncallShift.server_id == ctx.server.id,
                    ServerOncallShift.ends_at > now,
                    ServerOncallShift.starts_at < until,
                )
                .order_by(ServerOncallShift.starts_at)
            )
        ).all()
    )
    intervals = []
    per_user: dict[str, int] = {}
    warnings = []
    for row in rows:
        start = max(oncall_service.as_utc(row.starts_at), now)
        end = min(oncall_service.as_utc(row.ends_at), until)
        if end > start:
            intervals.append((start, end))
            per_user[row.user_id] = per_user.get(row.user_id, 0) + int(
                (end - start).total_seconds() // 60
            )
            if end - start > timedelta(hours=12):
                warnings.append(
                    {
                        "kind": "long_shift",
                        "message": f"存在超过 12 小时的长班次（{int((end - start).total_seconds() // 3600)} 小时）",
                        "minutes": int((end - start).total_seconds() // 60),
                        "user_id": row.user_id,
                    }
                )
    covered = 0
    gaps = []
    if ctx.server.oncall_user_id:
        covered = int((until - now).total_seconds() // 60)
    else:
        cursor = now
        for start, end in sorted(intervals):
            if start > cursor:
                gaps.append((cursor, start))
            cursor = max(cursor, end)
        if cursor < until:
            gaps.append((cursor, until))
        covered = int((until - now).total_seconds() // 60) - sum(
            int((end - start).total_seconds() // 60) for start, end in gaps
        )
        if gaps:
            warnings.insert(
                0,
                {
                    "kind": "gap",
                    "message": f"未来 {days} 天有 {len(gaps)} 段无人值班",
                    "minutes": sum(
                        int((end - start).total_seconds() // 60) for start, end in gaps
                    ),
                },
            )
    total = max(0, int((until - now).total_seconds() // 60))
    coverage = round(covered / total * 100, 1) if total else 100.0
    if per_user and len(per_user) > 1:
        top_user, top_minutes = max(per_user.items(), key=lambda item: item[1])
        share = top_minutes / sum(per_user.values())
        if share >= 0.6:
            warnings.append(
                {
                    "kind": "overload",
                    "message": f"一名成员承担了 {round(share * 100)}% 的值班时长",
                    "minutes": top_minutes,
                    "user_id": top_user,
                }
            )
    return {
        "days": days,
        "coverage_percent": coverage,
        "uncovered_minutes": total - covered,
        "gaps": [
            {"start": start.isoformat(), "end": end.isoformat()} for start, end in gaps[:10]
        ],
        "warnings": warnings,
    }


@router.get("/{server_id}/oncall/trend")
async def oncall_trend(
    days: int = Query(default=30, ge=1, le=90),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    start_day = now.date() - timedelta(days=days - 1)
    window_start = datetime.combine(start_day, datetime.min.time()).replace(tzinfo=UTC)
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift).where(
                    ServerOncallShift.server_id == ctx.server.id,
                    ServerOncallShift.ends_at > window_start,
                    ServerOncallShift.starts_at <= now,
                )
            )
        ).all()
    )
    items = []
    for offset in range(days):
        day = start_day + timedelta(days=offset)
        day_start = datetime.combine(day, datetime.min.time()).replace(tzinfo=UTC)
        day_end = day_start + timedelta(days=1)
        effective_end = min(day_end, now)
        minutes = 0
        shift_count = 0
        if effective_end > day_start:
            for row in rows:
                start = max(oncall_service.as_utc(row.starts_at), day_start)
                end = min(oncall_service.as_utc(row.ends_at), effective_end)
                if end > start:
                    minutes += int((end - start).total_seconds() // 60)
                    shift_count += 1
        items.append(
            {
                "date": day.isoformat(),
                "minutes": minutes,
                "shift_count": shift_count,
            }
        )
    return {
        "days": days,
        "total_minutes": sum(item["minutes"] for item in items),
        "items": items,
    }


@router.get("/{server_id}/oncall/stats")
async def oncall_stats(
    days: int = Query(default=30, ge=1, le=365),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    window_start = now - timedelta(days=days)
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift).where(
                    ServerOncallShift.server_id == ctx.server.id,
                    ServerOncallShift.ends_at > window_start,
                    ServerOncallShift.starts_at <= now,
                )
            )
        ).all()
    )
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }
    totals: dict[str, dict] = {}
    current_id = None
    for row in rows:
        start = max(oncall_service.as_utc(row.starts_at), window_start)
        end = min(oncall_service.as_utc(row.ends_at), now)
        minutes = max(0, int((end - start).total_seconds() // 60))
        item = totals.setdefault(
            row.user_id,
            {"user_id": row.user_id, "minutes": 0, "shift_count": 0, "current": False},
        )
        item["minutes"] += minutes
        item["shift_count"] += 1
        if oncall_service.as_utc(row.starts_at) <= now < oncall_service.as_utc(row.ends_at):
            item["current"] = True
            current_id = row.user_id
    items = []
    for user_id, item in totals.items():
        user = users.get(user_id)
        items.append(
            {
                **item,
                "user_name": user.display_name if user else "已注销用户",
            }
        )
    items.sort(key=lambda item: (-item["minutes"], item["user_name"].lower()))
    return {
        "days": days,
        "total_minutes": sum(item["minutes"] for item in items),
        "current_user_id": current_id,
        "items": items,
    }


@router.get("/{server_id}/oncall/history")
async def oncall_history(
    limit: int = Query(default=20, ge=1, le=100),
    offset: int = Query(default=0, ge=0, le=5000),
    user_id: str = Query(default=""),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    stmt = select(ServerOncallShift).where(
        ServerOncallShift.server_id == ctx.server.id,
        ServerOncallShift.ends_at <= now,
    )
    if user_id:
        stmt = stmt.where(ServerOncallShift.user_id == user_id)
    rows = list(
        (
            await db.scalars(
                stmt.order_by(ServerOncallShift.ends_at.desc())
                .offset(offset)
                .limit(limit + 1)
            )
        ).all()
    )
    has_more = len(rows) > limit
    rows = rows[:limit]
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }
    return {
        "items": [
            {
                "id": row.id,
                "user_id": row.user_id,
                "user_name": users[row.user_id].display_name
                if row.user_id in users
                else "已注销用户",
                "starts_at": guild_admin.iso(row.starts_at),
                "ends_at": guild_admin.iso(row.ends_at),
                "note": row.note,
                "active": False,
            }
            for row in rows
        ],
        "has_more": has_more,
        "next_offset": offset + len(rows) if has_more else None,
    }


@router.get("/{server_id}/oncall/calendar")
async def oncall_calendar(
    days: int = Query(default=30, ge=7, le=31),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    now = utcnow()
    start = now.date()
    until = start + timedelta(days=days - 1)
    rows = list(
        (
            await db.scalars(
                select(ServerOncallShift)
                .where(
                    ServerOncallShift.server_id == ctx.server.id,
                    ServerOncallShift.ends_at > now,
                    ServerOncallShift.starts_at
                    < datetime.combine(until, datetime.max.time()).replace(tzinfo=UTC),
                )
                .order_by(ServerOncallShift.starts_at)
            )
        ).all()
    )
    users = {
        user.id: user
        for user in (
            await db.scalars(
                select(User).where(User.id.in_([row.user_id for row in rows] or [""]))
            )
        ).all()
    }

    def shift_out(row: ServerOncallShift) -> dict:
        return {
            "id": row.id,
            "user_id": row.user_id,
            "user_name": users[row.user_id].display_name
            if row.user_id in users
            else "已注销用户",
            "starts_at": guild_admin.iso(row.starts_at),
            "ends_at": guild_admin.iso(row.ends_at),
            "note": row.note,
            "active": oncall_service.as_utc(row.starts_at)
            <= now
            < oncall_service.as_utc(row.ends_at),
        }

    items = []
    for offset in range(days):
        day = start + timedelta(days=offset)
        day_shifts = [
            shift_out(row)
            for row in rows
            if oncall_service.as_utc(row.starts_at).date() <= day
            and oncall_service.as_utc(row.ends_at).date() >= day
        ]
        items.append(
            {
                "date": day.isoformat(),
                "weekday": day.isoweekday(),
                "shifts": day_shifts,
            }
        )
    return {"days": days, "start_date": start.isoformat(), "items": items}


@router.post("/{server_id}/oncall/shifts", status_code=201)
async def create_oncall_shift(
    body: OncallShiftIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    if await db.get(ServerMember, (ctx.server.id, body.user_id)) is None:
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "值班人必须是服务器成员", "user_id"
        )
    try:
        starts_at = oncall_service.parse_time(body.starts_at)
        ends_at = oncall_service.parse_time(body.ends_at)
    except ValueError:
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "时间格式应为 ISO 8601", "starts_at"
        ) from None
    if ends_at <= starts_at:
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "结束时间必须晚于开始时间", "ends_at"
        )
    if ends_at - starts_at > timedelta(days=30):
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "单次轮班最长 30 天", "ends_at"
        )
    overlap = await db.scalar(
        select(ServerOncallShift.id).where(
            ServerOncallShift.server_id == ctx.server.id,
            ServerOncallShift.starts_at < ends_at,
            ServerOncallShift.ends_at > starts_at,
        )
    )
    if overlap:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "轮班时间与已有安排重叠")
    shift = ServerOncallShift(
        id=new_id(),
        server_id=ctx.server.id,
        user_id=body.user_id,
        starts_at=starts_at,
        ends_at=ends_at,
        note=body.note.strip(),
        created_by=ctx.user.id,
    )
    db.add(shift)
    audit.log(
        db,
        ctx.server.id,
        ctx.user.id,
        audit.KIND_SERVER,
        f"添加值班轮班 / {body.user_id}",
    )
    await db.commit()
    user = await db.get(User, body.user_id)
    return {
        "id": shift.id,
        "user_id": shift.user_id,
        "user_name": user.display_name if user else "",
        "starts_at": guild_admin.iso(shift.starts_at),
        "ends_at": guild_admin.iso(shift.ends_at),
        "note": shift.note,
    }


@router.delete("/oncall/shifts/{shift_id}", status_code=204)
async def delete_oncall_shift(
    shift_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    shift = await db.get(ServerOncallShift, shift_id)
    if shift is None:
        raise not_found("轮班")
    if await db.get(ServerMember, (shift.server_id, user.id)) is None:
        raise not_found("轮班")
    from app.services.permissions import effective_permissions

    perms = await effective_permissions(db, shift.server_id, user.id)
    if "MANAGE_SERVER" not in perms:
        raise ApiError(
            403, ErrorCode.FORBIDDEN, "缺少 MANAGE_SERVER", field="permission"
        )
    await db.delete(shift)
    audit.log(
        db,
        shift.server_id,
        user.id,
        audit.KIND_SERVER,
        f"删除值班轮班 / {shift.user_id}",
    )
    await db.commit()

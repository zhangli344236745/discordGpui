"""平台运营看板：用户、消息、服务器与审核概况。"""

from __future__ import annotations

from datetime import UTC, datetime, time, timedelta

from fastapi import APIRouter, Depends, Query
from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import platform_admin
from app.errors import not_found
from app.models import (
    Attachment,
    Channel,
    DmMessage,
    GroupDmMessage,
    Message,
    Report,
    Server,
    ServerTemplate,
    TemplateReport,
    User,
)
from app.schemas.guild import TemplateReportResolve, TemplateVisibilityIn

router = APIRouter(tags=["admin"])


@router.get("/admin/template-reports")
async def admin_template_reports(
    status: str = Query(default="pending", max_length=16),
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> list[dict]:
    query = select(TemplateReport, ServerTemplate, User).join(
        ServerTemplate, ServerTemplate.id == TemplateReport.template_id
    ).join(User, User.id == TemplateReport.reporter_id)
    if status:
        query = query.where(TemplateReport.status == status)
    rows = (
        await db.execute(query.order_by(TemplateReport.created_at.desc()).limit(200))
    ).all()
    return [
        {
            "id": report.id,
            "status": report.status,
            "reason": report.reason,
            "detail": report.detail,
            "created_at": report.created_at.isoformat().replace("+00:00", "Z"),
            "reporter": {
                "id": reporter.id,
                "name": reporter.display_name,
            },
            "template": {
                "id": template.id,
                "code": template.code,
                "name": template.name,
                "taken_down": template.taken_down,
            },
        }
        for report, template, reporter in rows
    ]


@router.post("/admin/template-reports/{report_id}/resolve")
async def resolve_template_report(
    report_id: str,
    body: TemplateReportResolve,
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> dict:
    report = await db.get(TemplateReport, report_id)
    if report is None:
        raise not_found("模板举报")
    template = await db.get(ServerTemplate, report.template_id)
    if body.action == "takedown" and template is not None:
        template.taken_down = True
        report.status = "resolved"
    else:
        report.status = "rejected"
    await db.commit()
    return {
        "id": report.id,
        "status": report.status,
        "template_taken_down": bool(template and template.taken_down),
        "note": body.note,
    }


@router.patch("/admin/templates/{template_id}/visibility")
async def set_template_visibility(
    template_id: str,
    body: TemplateVisibilityIn,
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> dict:
    template = await db.get(ServerTemplate, template_id)
    if template is None:
        raise not_found("服务器模板")
    template.taken_down = body.taken_down
    await db.commit()
    return {"id": template.id, "taken_down": template.taken_down}


@router.get("/admin/overview")
async def admin_overview(
    days: int = Query(default=7, ge=1, le=90),
    _: User = Depends(platform_admin),
    db: AsyncSession = Depends(get_db),
) -> dict:
    now = utcnow()
    start_day = now.date() - timedelta(days=days - 1)
    cutoff = datetime.combine(start_day, time.min).replace(tzinfo=UTC)
    start = cutoff.replace(tzinfo=None)

    channel_rows = (
        await db.execute(
            select(Message.created_at, Message.author_id)
            .join(Channel, Channel.id == Message.channel_id)
            .where(Message.deleted_at.is_(None), Message.created_at >= start)
        )
    ).all()
    dm_rows = (
        await db.execute(
            select(DmMessage.created_at, DmMessage.author_id).where(
                DmMessage.deleted_at.is_(None), DmMessage.created_at >= start
            )
        )
    ).all()
    group_rows = (
        await db.execute(
            select(GroupDmMessage.created_at, GroupDmMessage.author_id).where(
                GroupDmMessage.deleted_at.is_(None), GroupDmMessage.created_at >= start
            )
        )
    ).all()

    authors: set[str] = set()
    per_day: dict[str, dict] = {}
    for created_at, author_id in [*channel_rows, *dm_rows, *group_rows]:
        authors.add(author_id)
        key = created_at.date().isoformat()
        bucket = per_day.setdefault(key, {"messages": 0, "authors": set()})
        bucket["messages"] += 1
        bucket["authors"].add(author_id)
    active_users = 0
    if authors:
        active_users = int(
            await db.scalar(
                select(func.count())
                .select_from(User)
                .where(User.id.in_(authors), User.is_bot.is_(False))
            )
            or 0
        )

    total_users = int(
        await db.scalar(select(func.count()).select_from(User).where(User.is_bot.is_(False)))
        or 0
    )
    new_users = int(
        await db.scalar(
            select(func.count())
            .select_from(User)
            .where(User.is_bot.is_(False), User.created_at >= start)
        )
        or 0
    )
    total_servers = int(
        await db.scalar(select(func.count()).select_from(Server)) or 0
    )
    public_servers = int(
        await db.scalar(
            select(func.count())
            .select_from(Server)
            .where(Server.is_public.is_(True), Server.discovery_status == "approved")
        )
        or 0
    )
    pending_reports = int(
        await db.scalar(
            select(func.count())
            .select_from(Report)
            .where(Report.status == "pending")
        )
        or 0
    )
    storage_bytes = int(
        await db.scalar(select(func.coalesce(func.sum(Attachment.size), 0))) or 0
    )

    top_rows = (
        await db.execute(
            select(Channel.server_id, func.count())
            .join(Message, Message.channel_id == Channel.id)
            .where(Message.deleted_at.is_(None), Message.created_at >= start)
            .group_by(Channel.server_id)
            .order_by(func.count().desc())
            .limit(10)
        )
    ).all()
    servers = {
        server.id: server.name
        for server in (
            await db.scalars(
                select(Server).where(Server.id.in_([row[0] for row in top_rows] or [""]))
            )
        ).all()
    }

    daily = []
    for offset in range(days):
        day = start_day + timedelta(days=offset)
        key = day.isoformat()
        bucket = per_day.get(key, {"messages": 0, "authors": set()})
        day_authors = bucket["authors"]
        day_active = 0
        if day_authors:
            day_active = int(
                await db.scalar(
                    select(func.count())
                    .select_from(User)
                    .where(User.id.in_(day_authors), User.is_bot.is_(False))
                )
                or 0
            )
        daily.append(
            {
                "date": key,
                "messages": bucket["messages"],
                "active_users": day_active,
            }
        )

    return {
        "days": days,
        "total_users": total_users,
        "new_users": new_users,
        "active_users": active_users,
        "total_servers": total_servers,
        "public_servers": public_servers,
        "pending_reports": pending_reports,
        "messages": sum(item["messages"] for item in daily),
        "storage_bytes": storage_bytes,
        "daily": daily,
        "top_servers": [
            {"server_id": server_id, "name": servers.get(server_id, "已删除服务器"), "messages": int(count)}
            for server_id, count in top_rows
        ],
    }

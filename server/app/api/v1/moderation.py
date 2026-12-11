"""自动审核规则与审核日志。"""

from datetime import datetime, timedelta

from fastapi import APIRouter, Depends, Query
from sqlalchemy import delete, func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db, utcnow
from app.deps import ServerContext, current_user, server_context
from app.errors import ApiError, ErrorCode, conflict, forbidden, not_found
from app.ids import new_id
from app.models import (
    AuditEntry,
    AutoModHoliday,
    AutoModKeyword,
    AutoModRule,
    Category,
    Channel,
    Role,
    Server,
    ServerMember,
    User,
)
from app.realtime import outbox
from app.realtime.events import Event
from app.schemas.community import (
    AutoModHolidayIn,
    AutoModImportIn,
    AutoModRuleIn,
    AutoModRulePatch,
    AutoModTestIn,
)
from app.services import audit, automod, guild_admin
from app.services.permissions import effective_permissions

router = APIRouter(tags=["moderation"])


def _rule_out(rule: AutoModRule, keywords: list[str]) -> dict:
    config = rule.config or {}
    return {
        "id": rule.id,
        "server_id": rule.server_id,
        "name": rule.name,
        "enabled": rule.enabled,
        "action": rule.action,
        "trigger": rule.trigger,
        "keywords": keywords,
        "allow_domains": [str(item) for item in config.get("allow_domains", [])],
        "max_links": int(config.get("max_links", 0)),
        "mention_limit": int(config.get("mention_limit", 5)),
        "rate_limit": int(config.get("rate_limit", 10)),
        "rate_window_seconds": int(config.get("rate_window_seconds", 10)),
        "exempt_role_ids": [str(item) for item in config.get("exempt_role_ids", [])],
        "exempt_channel_ids": [
            str(item) for item in config.get("exempt_channel_ids", [])
        ],
        "exempt_category_ids": [
            str(item) for item in config.get("exempt_category_ids", [])
        ],
        "active_from": str(config.get("active_from") or ""),
        "active_until": str(config.get("active_until") or ""),
        "daily_from": str(config.get("daily_from") or ""),
        "daily_until": str(config.get("daily_until") or ""),
        "daily_days": sorted(int(item) for item in config.get("daily_days") or []),
        "holiday_mode": str(config.get("holiday_mode") or "normal"),
        "created_at": guild_admin.iso(rule.created_at),
    }


async def _keywords(db: AsyncSession, rule_id: str) -> list[str]:
    return list(
        (await db.scalars(select(AutoModKeyword.keyword).where(AutoModKeyword.rule_id == rule_id))).all()
    )


async def _rule_scope(db: AsyncSession, rule_id: str, user: User) -> tuple[AutoModRule, Server, set[str]]:
    rule = await db.get(AutoModRule, rule_id)
    if rule is None:
        raise not_found("自动审核规则")
    server = await db.get(Server, rule.server_id)
    if server is None:
        raise not_found("自动审核规则")
    if await db.get(ServerMember, (server.id, user.id)) is None:
        raise not_found("自动审核规则")
    perms = await effective_permissions(db, server.id, user.id)
    return rule, server, perms


def _clean_keywords(values: list[str], *, require: bool = False) -> list[str]:
    cleaned: list[str] = []
    for value in values:
        word = value.strip()
        if word and word not in cleaned:
            cleaned.append(word)
    if require and not cleaned:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "关键词不能为空", "keywords")
    return cleaned


async def _clean_exempt_roles(
    db: AsyncSession, server_id: str, values: list[str]
) -> list[str]:
    cleaned = list(dict.fromkeys(item.strip() for item in values if item.strip()))
    if not cleaned:
        return []
    existing = set(
        (
            await db.scalars(
                select(Role.id).where(Role.server_id == server_id, Role.id.in_(cleaned))
            )
        ).all()
    )
    if existing != set(cleaned):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "豁免角色不存在", "exempt_role_ids")
    return cleaned


async def _clean_exempt_channels(
    db: AsyncSession, server_id: str, values: list[str]
) -> list[str]:
    cleaned = list(dict.fromkeys(item.strip() for item in values if item.strip()))
    if not cleaned:
        return []
    existing = set(
        (
            await db.scalars(
                select(Channel.id).where(
                    Channel.server_id == server_id, Channel.id.in_(cleaned)
                )
            )
        ).all()
    )
    if existing != set(cleaned):
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "豁免频道不存在", "exempt_channel_ids")
    return cleaned


async def _clean_exempt_categories(
    db: AsyncSession, server_id: str, values: list[str]
) -> list[str]:
    cleaned = list(dict.fromkeys(item.strip() for item in values if item.strip()))
    if not cleaned:
        return []
    existing = set(
        (
            await db.scalars(
                select(Category.id).where(
                    Category.server_id == server_id, Category.id.in_(cleaned)
                )
            )
        ).all()
    )
    if existing != set(cleaned):
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "豁免类别不存在", "exempt_category_ids"
        )
    return cleaned


def _clean_schedule(active_from: str, active_until: str) -> tuple[str, str]:
    start_text = active_from.strip()
    end_text = active_until.strip()
    try:
        start = automod.parse_schedule(start_text)
        end = automod.parse_schedule(end_text)
    except ValueError:
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "时间格式应为 ISO 8601", "active_from"
        ) from None
    if start is not None and end is not None and start >= end:
        raise ApiError(
            400,
            ErrorCode.VALIDATION_ERROR,
            "生效时间必须早于结束时间",
            "active_from",
        )
    return (
        start.isoformat().replace("+00:00", "Z") if start else "",
        end.isoformat().replace("+00:00", "Z") if end else "",
    )


def _clean_daily(
    active_from: str, active_until: str, days: list[int]
) -> tuple[str, str, list[int]]:
    start_text = active_from.strip()
    end_text = active_until.strip()
    cleaned_days = sorted({int(item) for item in days})
    if any(item < 1 or item > 7 for item in cleaned_days):
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "星期必须在 1–7 之间", "daily_days"
        )
    if bool(start_text) != bool(end_text):
        raise ApiError(
            400,
            ErrorCode.VALIDATION_ERROR,
            "每日时段需要同时填写开始与结束",
            "daily_from",
        )
    if not start_text:
        if cleaned_days:
            raise ApiError(
                400,
                ErrorCode.VALIDATION_ERROR,
                "选择星期前请先填写每日时段",
                "daily_days",
            )
        return "", "", []
    try:
        start, end = automod._minutes(start_text), automod._minutes(end_text)
    except ValueError:
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "每日时段格式应为 HH:MM", "daily_from"
        ) from None
    if start == end:
        raise ApiError(
            400, ErrorCode.VALIDATION_ERROR, "每日开始与结束不能相同", "daily_from"
        )
    return start_text, end_text, cleaned_days


def _clean_domains(values: list[str]) -> list[str]:
    cleaned: list[str] = []
    for value in values:
        domain = value.strip().lower()
        for prefix in ("https://", "http://"):
            if domain.startswith(prefix):
                domain = domain[len(prefix) :]
        domain = domain.split("/", 1)[0].split(":", 1)[0].lstrip(".")
        if domain.startswith("www."):
            domain = domain[4:]
        if domain and domain not in cleaned:
            cleaned.append(domain)
    return cleaned[:50]


@router.get("/servers/{server_id}/automod/rules")
async def list_automod_rules(
    ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)
) -> list[dict]:
    ctx.require("MANAGE_SERVER")
    rules = list(
        (await db.scalars(select(AutoModRule).where(AutoModRule.server_id == ctx.server.id))).all()
    )
    return [_rule_out(rule, await _keywords(db, rule.id)) for rule in rules]


@router.post("/servers/{server_id}/automod/rules", status_code=201)
async def create_automod_rule(
    body: AutoModRuleIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    keywords = _clean_keywords(body.keywords)
    exempt_roles = await _clean_exempt_roles(db, ctx.server.id, body.exempt_role_ids)
    exempt_channels = await _clean_exempt_channels(
        db, ctx.server.id, body.exempt_channel_ids
    )
    exempt_categories = await _clean_exempt_categories(
        db, ctx.server.id, body.exempt_category_ids
    )
    active_from, active_until = _clean_schedule(body.active_from, body.active_until)
    daily_from, daily_until, daily_days = _clean_daily(
        body.daily_from, body.daily_until, body.daily_days
    )
    rule = AutoModRule(
        server_id=ctx.server.id,
        name=body.name.strip(),
        enabled=body.enabled,
        action=body.action,
        trigger=body.trigger,
        config={
            "allow_domains": _clean_domains(body.allow_domains),
            "max_links": body.max_links,
            "mention_limit": body.mention_limit,
            "rate_limit": body.rate_limit,
            "rate_window_seconds": body.rate_window_seconds,
            "exempt_role_ids": exempt_roles,
            "exempt_channel_ids": exempt_channels,
            "exempt_category_ids": exempt_categories,
            "active_from": active_from,
            "active_until": active_until,
            "daily_from": daily_from,
            "daily_until": daily_until,
            "daily_days": daily_days,
            "holiday_mode": body.holiday_mode,
        },
    )
    db.add(rule)
    await db.flush()
    for word in keywords:
        db.add(AutoModKeyword(rule_id=rule.id, keyword=word))
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, f"创建了自动审核规则 / {rule.name}")
    payload = _rule_out(rule, keywords)
    outbox.queue(db, "server", ctx.server.id, Event.AUTOMOD_RULE_CREATE, payload)
    await db.commit()
    return payload


@router.patch("/automod/rules/{rule_id}")
async def patch_automod_rule(
    rule_id: str,
    body: AutoModRulePatch,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    rule, server, perms = await _rule_scope(db, rule_id, user)
    if "MANAGE_SERVER" not in perms:
        raise forbidden("MANAGE_SERVER")

    if body.name is not None:
        rule.name = body.name.strip()
    if body.action is not None:
        rule.action = body.action
    if body.enabled is not None:
        rule.enabled = body.enabled
    if body.trigger is not None:
        rule.trigger = body.trigger
    config = dict(rule.config or {})
    if body.allow_domains is not None:
        config["allow_domains"] = _clean_domains(body.allow_domains)
    if body.max_links is not None:
        config["max_links"] = body.max_links
    if body.mention_limit is not None:
        config["mention_limit"] = body.mention_limit
    if body.rate_limit is not None:
        config["rate_limit"] = body.rate_limit
    if body.rate_window_seconds is not None:
        config["rate_window_seconds"] = body.rate_window_seconds
    if body.exempt_role_ids is not None:
        config["exempt_role_ids"] = await _clean_exempt_roles(
            db, server.id, body.exempt_role_ids
        )
    if body.exempt_channel_ids is not None:
        config["exempt_channel_ids"] = await _clean_exempt_channels(
            db, server.id, body.exempt_channel_ids
        )
    if body.exempt_category_ids is not None:
        config["exempt_category_ids"] = await _clean_exempt_categories(
            db, server.id, body.exempt_category_ids
        )
    if body.active_from is not None or body.active_until is not None:
        active_from, active_until = _clean_schedule(
            body.active_from
            if body.active_from is not None
            else str(config.get("active_from") or ""),
            body.active_until
            if body.active_until is not None
            else str(config.get("active_until") or ""),
        )
        config["active_from"] = active_from
        config["active_until"] = active_until
    if (
        body.daily_from is not None
        or body.daily_until is not None
        or body.daily_days is not None
    ):
        daily_from, daily_until, daily_days = _clean_daily(
            body.daily_from
            if body.daily_from is not None
            else str(config.get("daily_from") or ""),
            body.daily_until
            if body.daily_until is not None
            else str(config.get("daily_until") or ""),
            body.daily_days
            if body.daily_days is not None
            else [int(item) for item in config.get("daily_days") or []],
        )
        config["daily_from"] = daily_from
        config["daily_until"] = daily_until
        config["daily_days"] = daily_days
    if body.holiday_mode is not None:
        config["holiday_mode"] = body.holiday_mode
    rule.config = config
    keywords = await _keywords(db, rule.id)
    if body.keywords is not None:
        keywords = _clean_keywords(body.keywords, require=True)
        await db.execute(delete(AutoModKeyword).where(AutoModKeyword.rule_id == rule.id))
        for word in keywords:
            db.add(AutoModKeyword(rule_id=rule.id, keyword=word))

    audit.log(db, server.id, user.id, audit.KIND_SERVER, f"更新了自动审核规则 / {rule.name}")
    payload = _rule_out(rule, keywords)
    outbox.queue(db, "server", server.id, Event.AUTOMOD_RULE_UPDATE, payload)
    await db.commit()
    return payload


@router.delete("/automod/rules/{rule_id}")
async def delete_automod_rule(
    rule_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    rule, server, perms = await _rule_scope(db, rule_id, user)
    if "MANAGE_SERVER" not in perms:
        raise forbidden("MANAGE_SERVER")
    await db.execute(delete(AutoModKeyword).where(AutoModKeyword.rule_id == rule.id))
    await db.delete(rule)
    audit.log(db, server.id, user.id, audit.KIND_SERVER, f"删除了自动审核规则 / {rule.name}")
    outbox.queue(db, "server", server.id, Event.AUTOMOD_RULE_DELETE, {"id": rule_id, "server_id": server.id})
    await db.commit()
    return {"deleted": True}


@router.post("/servers/{server_id}/automod/test")
async def test_automod(
    body: AutoModTestIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    result = await automod.scan(db, ctx.server.id, body.content)
    matches = [
        {"rule_id": hit.rule_id, "rule_name": hit.rule_name, "action": hit.action, "keyword": hit.keyword}
        for hit in ([result.blocked] if result.blocked else []) + result.warnings
    ]
    return {"blocked": result.blocked is not None, "matches": matches}


@router.get("/servers/{server_id}/automod/export")
async def export_automod_rules(
    ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)
) -> dict:
    ctx.require("MANAGE_SERVER")
    rules = list(
        (await db.scalars(select(AutoModRule).where(AutoModRule.server_id == ctx.server.id))).all()
    )
    items = []
    for rule in rules:
        payload = _rule_out(rule, await _keywords(db, rule.id))
        payload.pop("id", None)
        payload.pop("server_id", None)
        payload.pop("created_at", None)
        items.append(payload)
    return {"version": 1, "rules": items}


@router.post("/servers/{server_id}/automod/import")
async def import_automod_rules(
    body: AutoModImportIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    existing_names = set(
        (
            await db.scalars(
                select(AutoModRule.name).where(AutoModRule.server_id == ctx.server.id)
            )
        ).all()
    )
    role_ids = set(
        (await db.scalars(select(Role.id).where(Role.server_id == ctx.server.id))).all()
    )
    channel_ids = set(
        (await db.scalars(select(Channel.id).where(Channel.server_id == ctx.server.id))).all()
    )
    category_ids = set(
        (await db.scalars(select(Category.id).where(Category.server_id == ctx.server.id))).all()
    )
    schedules = [
        _clean_schedule(item.active_from, item.active_until) for item in body.rules
    ]
    dailies = [
        _clean_daily(item.daily_from, item.daily_until, item.daily_days)
        for item in body.rules
    ]
    created: list[dict] = []
    skipped = 0
    for index, item in enumerate(body.rules):
        name = item.name.strip()
        if name in existing_names:
            skipped += 1
            continue
        existing_names.add(name)
        keywords = _clean_keywords(item.keywords)
        rule = AutoModRule(
            server_id=ctx.server.id,
            name=name,
            enabled=item.enabled,
            action=item.action,
            trigger=item.trigger,
            config={
                "allow_domains": _clean_domains(item.allow_domains),
                "max_links": item.max_links,
                "mention_limit": item.mention_limit,
                "rate_limit": item.rate_limit,
                "rate_window_seconds": item.rate_window_seconds,
                "exempt_role_ids": [rid for rid in item.exempt_role_ids if rid in role_ids],
                "exempt_channel_ids": [
                    cid for cid in item.exempt_channel_ids if cid in channel_ids
                ],
                "exempt_category_ids": [
                    cid for cid in item.exempt_category_ids if cid in category_ids
                ],
                "active_from": schedules[index][0],
                "active_until": schedules[index][1],
                "daily_from": dailies[index][0],
                "daily_until": dailies[index][1],
                "daily_days": dailies[index][2],
                "holiday_mode": item.holiday_mode,
            },
        )
        db.add(rule)
        await db.flush()
        for word in keywords:
            db.add(AutoModKeyword(rule_id=rule.id, keyword=word))
        payload = _rule_out(rule, keywords)
        created.append(payload)
        outbox.queue(db, "server", ctx.server.id, Event.AUTOMOD_RULE_CREATE, payload)
    if created:
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            f"导入了 {len(created)} 条自动审核规则",
        )
    await db.commit()
    return {"created": len(created), "skipped": skipped, "rules": created}


@router.get("/servers/{server_id}/automod/holidays")
async def list_automod_holidays(
    ctx: ServerContext = Depends(server_context), db: AsyncSession = Depends(get_db)
) -> list[dict]:
    ctx.require("MANAGE_SERVER")
    rows = list(
        (
            await db.scalars(
                select(AutoModHoliday)
                .where(AutoModHoliday.server_id == ctx.server.id)
                .order_by(AutoModHoliday.date)
            )
        ).all()
    )
    return [
        {"id": row.id, "date": row.date, "name": row.name}
        for row in rows
    ]


@router.post("/servers/{server_id}/automod/holidays", status_code=201)
async def create_automod_holiday(
    body: AutoModHolidayIn,
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    try:
        datetime.strptime(body.date, "%Y-%m-%d")
    except ValueError:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "日期格式应为 YYYY-MM-DD", "date") from None
    count = await db.scalar(
        select(func.count())
        .select_from(AutoModHoliday)
        .where(AutoModHoliday.server_id == ctx.server.id)
    )
    if (count or 0) >= 90:
        raise ApiError(400, ErrorCode.VALIDATION_ERROR, "最多 90 个节假日", "date")
    if await db.scalar(
        select(AutoModHoliday.id).where(
            AutoModHoliday.server_id == ctx.server.id,
            AutoModHoliday.date == body.date,
        )
    ):
        raise conflict("该日期已存在")
    row = AutoModHoliday(
        id=new_id(),
        server_id=ctx.server.id,
        date=body.date,
        name=body.name.strip(),
        created_by=ctx.user.id,
    )
    db.add(row)
    audit.log(db, ctx.server.id, ctx.user.id, audit.KIND_SERVER, f"添加节假日 / {body.date}")
    await db.commit()
    return {"id": row.id, "date": row.date, "name": row.name}


@router.delete("/automod/holidays/{holiday_id}", status_code=204)
async def delete_automod_holiday(
    holiday_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    row = await db.get(AutoModHoliday, holiday_id)
    if row is None:
        raise not_found("节假日")
    server = await db.get(Server, row.server_id)
    if server is None:
        raise not_found("节假日")
    if await db.get(ServerMember, (server.id, user.id)) is None:
        raise not_found("节假日")
    perms = await effective_permissions(db, server.id, user.id)
    if "MANAGE_SERVER" not in perms:
        raise forbidden("MANAGE_SERVER")
    await db.delete(row)
    audit.log(db, server.id, user.id, audit.KIND_SERVER, f"删除节假日 / {row.date}")
    await db.commit()


@router.get("/servers/{server_id}/audit")
async def list_audit(
    kind: str = "",
    before: str | None = None,
    limit: int = Query(default=50, le=100),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    ctx.require("MANAGE_SERVER")
    stmt = select(AuditEntry, User).join(User, User.id == AuditEntry.actor_id).where(
        AuditEntry.server_id == ctx.server.id
    )
    if kind:
        stmt = stmt.where(AuditEntry.kind == kind)
    if before:
        stmt = stmt.where(AuditEntry.id < before)
    rows = (await db.execute(stmt.order_by(AuditEntry.id.desc()).limit(limit + 1))).all()
    has_more = len(rows) > limit
    rows = rows[:limit]
    now = utcnow()
    return {
        "items": [
            {
                "id": entry.id,
                "server_id": entry.server_id,
                "kind": entry.kind,
                "actor": {
                    "id": actor.id,
                    "display_name": actor.display_name,
                    "avatar_color": actor.avatar_color,
                },
                "detail": entry.detail,
                "target": entry.target,
                "created_at": guild_admin.iso(entry.created_at),
                "minutes_ago": max(
                    0,
                    int(
                        (
                            now
                            - (
                                entry.created_at.replace(tzinfo=now.tzinfo)
                                if entry.created_at.tzinfo is None
                                else entry.created_at
                            )
                        ).total_seconds()
                        // 60
                    ),
                ),
            }
            for entry, actor in rows
        ],
        "has_more": has_more,
    }


@router.delete("/servers/{server_id}/audit")
async def clear_audit(
    older_than_days: int | None = Query(default=None, ge=1, le=365),
    ctx: ServerContext = Depends(server_context),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if not ctx.is_owner:
        raise forbidden("MANAGE_SERVER")
    stmt = delete(AuditEntry).where(AuditEntry.server_id == ctx.server.id)
    if older_than_days is not None:
        stmt = stmt.where(
            AuditEntry.created_at < utcnow() - timedelta(days=older_than_days)
        )
    result = await db.execute(stmt)
    deleted = result.rowcount or 0
    if older_than_days is not None:
        audit.log(
            db,
            ctx.server.id,
            ctx.user.id,
            audit.KIND_SERVER,
            f"清理了 {older_than_days} 天前的审计日志 / {deleted} 条",
        )
    await db.commit()
    return {"deleted": deleted}

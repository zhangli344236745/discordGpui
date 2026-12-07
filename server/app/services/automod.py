"""自动审核：关键词、链接过滤/链接刷屏、提及刷屏。

block 阻止落库，warn 落库但回传警告。所有规则按消息内容同步判定，
不依赖后台任务，保证消息接口的拒绝语义稳定。
"""

import re
from dataclasses import dataclass, field
from datetime import UTC, datetime, timedelta
from urllib.parse import urlparse

from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import utcnow
from app.models import (
    AutoModHoliday,
    AutoModKeyword,
    AutoModRule,
    Channel,
    MemberRole,
    Message,
)

URL_RE = re.compile(r"https?://[^\s<>\"'）】]+", re.IGNORECASE)
MENTION_RE = re.compile(r"@([\w\-\u4e00-\u9fff]{1,32})")


@dataclass
class AutoModHit:
    rule_id: str
    rule_name: str
    action: str
    keyword: str


@dataclass
class AutoModResult:
    blocked: AutoModHit | None = None
    warnings: list[AutoModHit] = field(default_factory=list)

    @property
    def is_blocked(self) -> bool:
        return self.blocked is not None


def parse_schedule(value: str) -> datetime | None:
    raw = value.strip()
    if not raw:
        return None
    parsed = datetime.fromisoformat(raw.replace("Z", "+00:00"))
    return parsed if parsed.tzinfo else parsed.replace(tzinfo=UTC)


def _minutes(value: str) -> int | None:
    raw = value.strip()
    if not raw:
        return None
    hour, minute = raw.split(":", 1)
    return int(hour) * 60 + int(minute)


def schedule_allows(
    config: dict, now: datetime | None = None, is_holiday: bool = False
) -> bool:
    now = now or utcnow()
    try:
        start = parse_schedule(str(config.get("active_from") or ""))
        end = parse_schedule(str(config.get("active_until") or ""))
        daily_start = _minutes(str(config.get("daily_from") or ""))
        daily_end = _minutes(str(config.get("daily_until") or ""))
        daily_days = {int(item) for item in config.get("daily_days") or []}
    except ValueError:
        return True
    if start is not None and now < start:
        return False
    if end is not None and now > end:
        return False
    mode = str(config.get("holiday_mode") or "normal")
    if is_holiday and mode == "inactive":
        return False
    if is_holiday and mode == "active":
        return True
    if daily_days and now.isoweekday() not in daily_days:
        return False
    if daily_start is not None and daily_end is not None:
        current = now.hour * 60 + now.minute
        if daily_start <= daily_end:
            if not (daily_start <= current < daily_end):
                return False
        elif not (current >= daily_start or current < daily_end):
            return False
    return True


def _host(url: str) -> str:
    try:
        return (urlparse(url).hostname or "").lower()
    except ValueError:
        return ""


def _domain_allowed(host: str, domains: list[str]) -> bool:
    return any(host == domain or host.endswith("." + domain) for domain in domains if domain)


def _match_link(content: str, config: dict) -> str | None:
    urls = URL_RE.findall(content)
    if not urls:
        return None
    max_links = int(config.get("max_links") or 0)
    if max_links > 0 and len(urls) > max_links:
        return f"{len(urls)} 个链接"
    domains = [str(item).lower() for item in config.get("allow_domains") or []]
    if domains:
        for url in urls:
            host = _host(url)
            if host and not _domain_allowed(host, domains):
                return url
    return None


def _match_mentions(content: str, config: dict) -> str | None:
    limit = int(config.get("mention_limit") or 5)
    count = len(MENTION_RE.findall(content))
    if count >= limit:
        return f"{count} 次提及（上限 {limit}）"
    return None


async def _recent_count(
    db: AsyncSession, server_id: str, user_id: str, window_seconds: int
) -> int:
    cutoff = utcnow() - timedelta(seconds=window_seconds)
    return int(
        await db.scalar(
            select(func.count())
            .select_from(Message)
            .join(Channel, Channel.id == Message.channel_id)
            .where(
                Channel.server_id == server_id,
                Message.author_id == user_id,
                Message.deleted_at.is_(None),
                Message.created_at > cutoff,
            )
        )
        or 0
    )


async def scan(
    db: AsyncSession,
    server_id: str,
    content: str,
    *,
    user_id: str | None = None,
    channel_id: str | None = None,
    category_id: str | None = None,
    apply_rate: bool = True,
) -> AutoModResult:
    result = AutoModResult()
    if not content.strip():
        return result

    rules = list(
        (
            await db.scalars(
                select(AutoModRule).where(
                    AutoModRule.server_id == server_id,
                    AutoModRule.enabled.is_(True),
                )
            )
        ).all()
    )
    if not rules:
        return result

    keyword_rules = [rule for rule in rules if rule.trigger == "keyword"]
    by_rule: dict[str, list[str]] = {}
    if keyword_rules:
        keywords = list(
            (
                await db.scalars(
                    select(AutoModKeyword).where(
                        AutoModKeyword.rule_id.in_([rule.id for rule in keyword_rules])
                    )
                )
            ).all()
        )
        for kw in keywords:
            by_rule.setdefault(kw.rule_id, []).append(kw.keyword)

    member_roles: set[str] = set()
    if user_id and any((rule.config or {}).get("exempt_role_ids") for rule in rules):
        member_roles = set(
            (
                await db.scalars(
                    select(MemberRole.role_id).where(
                        MemberRole.server_id == server_id,
                        MemberRole.user_id == user_id,
                    )
                )
            ).all()
        )

    today = utcnow().date().isoformat()
    holiday = await db.scalar(
        select(AutoModHoliday.id).where(
            AutoModHoliday.server_id == server_id, AutoModHoliday.date == today
        )
    )
    lowered = content.lower()
    for rule in rules:
        config = rule.config or {}
        if not schedule_allows(config, is_holiday=holiday is not None):
            continue
        exempt = {str(item) for item in config.get("exempt_role_ids") or []}
        if exempt & member_roles:
            continue
        exempt_channels = {str(item) for item in config.get("exempt_channel_ids") or []}
        if channel_id and channel_id in exempt_channels:
            continue
        exempt_categories = {
            str(item) for item in config.get("exempt_category_ids") or []
        }
        if category_id and category_id in exempt_categories:
            continue
        detail: str | None = None
        if rule.trigger == "keyword":
            for word in by_rule.get(rule.id, []):
                needle = word.lower().strip()
                if needle and needle in lowered:
                    detail = word
                    break
        elif rule.trigger == "link":
            detail = _match_link(content, rule.config or {})
        elif rule.trigger == "mention_spam":
            detail = _match_mentions(content, rule.config or {})
        elif rule.trigger == "rate" and user_id and apply_rate:
            limit = int(config.get("rate_limit") or 10)
            window = int(config.get("rate_window_seconds") or 10)
            count = await _recent_count(db, server_id, user_id, window)
            if count >= limit:
                detail = f"{count} 条 / {window}s（上限 {limit}）"
        if detail is None:
            continue
        hit = AutoModHit(rule.id, rule.name, rule.action, detail)
        if rule.action == "block":
            result.blocked = result.blocked or hit
        else:
            result.warnings.append(hit)
    return result

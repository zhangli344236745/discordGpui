"""定期采样健康状态，为 SLA 报表积累数据。"""

import asyncio
import logging
from datetime import timedelta

from sqlalchemy import delete, func, select

from app.config import settings
from app.db import SessionLocal, utcnow
from app.ids import new_id
from app.models import ServiceCheck, ServiceIncident, User
from app.services import health, notifications

log = logging.getLogger("server.health")


async def _notify_admins(db, title: str, body: str) -> None:  # noqa: ANN001
    emails = {
        item.strip().lower()
        for item in settings.platform_admin_emails.split(",")
        if item.strip()
    }
    if not emails:
        return
    users = (
        await db.scalars(
            select(User).where(
                func.lower(User.email).in_(emails), User.is_bot.is_(False)
            )
        )
    ).all()
    for user in users:
        notifications.create(
            db,
            user.id,
            "sla_alert",
            "ops",
            "sla",
            title=title,
            body=body,
        )


async def sample_once() -> int:
    async with SessionLocal() as db:
        items = await health.components(db)
        now = utcnow()
        overall = health.overall(items)
        degraded = [
            item["name"] for item in items if item["status"] != "operational"
        ]
        active = await db.scalar(
            select(ServiceIncident)
            .where(ServiceIncident.ended_at.is_(None))
            .order_by(ServiceIncident.started_at.desc())
            .limit(1)
        )
        if overall == "degraded" and active is None:
            detail = "、".join(degraded)[:300]
            db.add(
                ServiceIncident(
                    id=new_id(),
                    started_at=now,
                    detail=detail,
                )
            )
            await _notify_admins(
                db, "服务降级", f"以下组件降级：{detail}"
            )
        elif overall == "operational" and active is not None:
            active.ended_at = now
            minutes = int(
                (
                    now.replace(tzinfo=None)
                    - active.started_at.replace(tzinfo=None)
                ).total_seconds()
                // 60
            )
            await _notify_admins(
                db,
                "服务恢复",
                f"服务已恢复，持续约 {minutes} 分钟。",
            )
        for item in items:
            db.add(
                ServiceCheck(
                    id=new_id(),
                    component=item["key"],
                    status=item["status"],
                    checked_at=now,
                )
            )
        cutoff = now - timedelta(days=settings.health_retention_days)
        await db.execute(delete(ServiceCheck).where(ServiceCheck.checked_at < cutoff))
        await db.commit()
        return len(items)


async def _run_forever() -> None:
    while True:
        try:
            await sample_once()
        except Exception:  # noqa: BLE001
            log.exception("health sample failed")
        await asyncio.sleep(max(30, settings.health_sample_seconds))


def start() -> asyncio.Task:
    return asyncio.create_task(_run_forever())


async def stop(task: asyncio.Task | None) -> None:
    if task is not None:
        task.cancel()
        try:
            await task
        except asyncio.CancelledError:
            pass

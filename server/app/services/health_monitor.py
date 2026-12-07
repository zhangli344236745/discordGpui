"""定期采样健康状态，为 SLA 报表积累数据。"""

import asyncio
import logging
from datetime import timedelta

from sqlalchemy import delete

from app.config import settings
from app.db import SessionLocal, utcnow
from app.ids import new_id
from app.models import ServiceCheck
from app.services import health

log = logging.getLogger("server.health")


async def sample_once() -> int:
    async with SessionLocal() as db:
        items = await health.components(db)
        now = utcnow()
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

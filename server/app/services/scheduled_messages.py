"""定时消息投递：扫描到期 pending 项，复用现有发送路径。"""

from __future__ import annotations

import asyncio
import logging
from datetime import datetime

from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.errors import ApiError
from app.models import ScheduledMessage, User

log = logging.getLogger("server.scheduled")
SCAN_SECONDS = 15
BATCH_SIZE = 10


def _sent_id(value: object) -> str:
    if hasattr(value, "id"):
        return str(value.id)
    if isinstance(value, dict):
        return str(value.get("id", ""))
    return ""


async def _deliver_one(row: ScheduledMessage, user: User) -> str:
    # 延迟导入：复用 API 的发送逻辑，确保权限/自动审核/慢速模式/广播一致。
    from app.api.v1 import dms as dm_api
    from app.api.v1 import group_dms as group_api
    from app.api.v1 import messages as channel_api
    from app.schemas.dm import DmMessageCreate
    from app.schemas.message import MessageCreate

    nonce = f"sched-{row.id}"
    async with SessionLocal() as db:
        if row.scope_type == "channel":
            result = await channel_api.send_message(
                row.scope_id,
                MessageCreate(content=row.content, attachment_ids=row.attachment_ids or [], client_nonce=nonce),
                db,
                user,
                install=None,
            )
        elif row.scope_type == "dm":
            result = await dm_api.send_dm_message(
                row.scope_id,
                DmMessageCreate(content=row.content, attachment_ids=row.attachment_ids or [], client_nonce=nonce),
                db,
                user,
            )
        elif row.scope_type == "group":
            result = await group_api.send_message(
                row.scope_id,
                group_api.GroupMessageCreate(
                    content=row.content,
                    attachment_ids=row.attachment_ids or [],
                    client_nonce=nonce,
                ),
                db,
                user,
            )
        else:
            raise ApiError(400, "VALIDATION_ERROR", "未知会话类型", "kind")
    return _sent_id(result)


async def deliver_due(now: datetime | None = None) -> int:
    """投递到期定时消息；返回处理数量。单条失败不影响其他项。"""
    moment = now or utcnow()
    async with SessionLocal() as db:
        ids = list(
            (
                await db.scalars(
                    select(ScheduledMessage.id)
                    .where(
                        ScheduledMessage.status == "pending",
                        ScheduledMessage.send_at <= moment,
                    )
                    .order_by(ScheduledMessage.send_at.asc())
                    .limit(BATCH_SIZE)
                )
            ).all()
        )
    delivered = 0
    for message_id in ids:
        async with SessionLocal() as db:
            row = await db.get(ScheduledMessage, message_id)
            if row is None or row.status != "pending":
                continue
            user = await db.get(User, row.author_id)
            if user is None:
                row.status = "failed"
                row.error = "作者账号不存在"
                await db.commit()
                continue
            try:
                sent_id = await _deliver_one(row, user)
            except ApiError as error:
                row.status = "failed"
                row.error = error.message
            except Exception as error:  # noqa: BLE001 - 记录后继续处理其他项
                log.exception("scheduled delivery failed: %s", row.id)
                row.status = "failed"
                row.error = str(error)[:500]
            else:
                row.status = "sent"
                row.sent_message_id = sent_id or None
                row.error = ""
            delivered += 1
            await db.commit()
    return delivered


async def _run_forever() -> None:
    while True:
        try:
            await deliver_due()
        except Exception:  # noqa: BLE001 - 后台任务不能因单次失败退出
            log.exception("scheduled message scan failed")
        await asyncio.sleep(SCAN_SECONDS)


def start() -> asyncio.Task:
    return asyncio.create_task(_run_forever())


async def stop(task: asyncio.Task | None) -> None:
    if task is not None:
        task.cancel()
        try:
            await task
        except asyncio.CancelledError:
            pass

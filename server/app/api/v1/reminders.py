"""消息提醒接口。"""

from fastapi import APIRouter, Depends, Query, status
from pydantic import BaseModel, Field
from sqlalchemy.ext.asyncio import AsyncSession

from app.db import get_db
from app.deps import current_user
from app.models import User
from app.services import reminders

router = APIRouter(tags=["reminders"])


class ReminderCreate(BaseModel):
    kind: str = Field(pattern="^(channel|dm|group)$")
    message_id: str = Field(min_length=1, max_length=24)
    minutes: int = Field(ge=1, le=7 * 24 * 60)


@router.post("/reminders", status_code=status.HTTP_201_CREATED)
async def create_reminder(
    body: ReminderCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    return await reminders.create(db, user, body.kind, body.message_id, body.minutes)


@router.get("/reminders")
async def list_reminders(
    message_id: str | None = Query(default=None, max_length=24),
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    return await reminders.list_pending(db, user.id, message_id)


@router.delete("/reminders/{reminder_id}", status_code=status.HTTP_204_NO_CONTENT)
async def cancel_reminder(
    reminder_id: str,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> None:
    await reminders.cancel(db, user.id, reminder_id)

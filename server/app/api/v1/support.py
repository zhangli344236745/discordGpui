"""客户支持：问题反馈工单。"""

from fastapi import APIRouter, Depends, status
from pydantic import BaseModel, Field
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db
from app.deps import current_user
from app.ids import new_id
from app.models import SupportTicket, User
from app.services import ratelimit

router = APIRouter(tags=["support"])


class TicketCreate(BaseModel):
    category: str = Field(pattern="^(bug|account|security|other)$")
    subject: str = Field(min_length=3, max_length=120)
    body: str = Field(min_length=5, max_length=4000)


def _out(row: SupportTicket) -> dict:
    return {
        "id": row.id,
        "category": row.category,
        "subject": row.subject,
        "body": row.body,
        "status": row.status,
        "created_at": row.created_at.isoformat().replace("+00:00", "Z"),
        "updated_at": row.updated_at.isoformat().replace("+00:00", "Z"),
    }


@router.post("/support/tickets", status_code=status.HTTP_201_CREATED)
async def create_ticket(
    body: TicketCreate,
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> dict:
    ratelimit.check(
        f"support:{user.id}",
        settings.rate_limit_support_tickets,
        settings.rate_limit_support_ticket_window_seconds,
    )
    row = SupportTicket(
        id=new_id(),
        user_id=user.id,
        category=body.category,
        subject=body.subject.strip(),
        body=body.body.strip(),
        status="open",
    )
    db.add(row)
    await db.commit()
    return _out(row)


@router.get("/support/tickets")
async def list_tickets(
    db: AsyncSession = Depends(get_db),
    user: User = Depends(current_user),
) -> list[dict]:
    rows = (
        await db.scalars(
            select(SupportTicket)
            .where(SupportTicket.user_id == user.id)
            .order_by(SupportTicket.created_at.desc())
            .limit(50)
        )
    ).all()
    return [_out(row) for row in rows]

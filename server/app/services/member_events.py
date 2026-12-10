"""成员加入/离开事件记录。"""

from sqlalchemy.ext.asyncio import AsyncSession

from app.models import MemberEvent


def record(
    db: AsyncSession,
    server_id: str,
    user_id: str,
    kind: str,
    source: str = "",
) -> None:
    db.add(
        MemberEvent(
            server_id=server_id,
            user_id=user_id,
            kind=kind,
            source=source,
        )
    )

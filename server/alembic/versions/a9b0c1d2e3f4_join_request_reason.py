"""join request reject reason and decided_at"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "a9b0c1d2e3f4"
down_revision: str | Sequence[str] | None = "e7f8a9b0c1d2"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "join_requests",
        sa.Column("reject_reason", sa.String(length=200), nullable=False, server_default=""),
    )
    op.add_column(
        "join_requests",
        sa.Column("decided_at", sa.DateTime(timezone=True), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("join_requests", "decided_at")
    op.drop_column("join_requests", "reject_reason")

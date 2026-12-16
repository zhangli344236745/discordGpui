"""join question and answers"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "e2f3a4b5c6d8"
down_revision: str | Sequence[str] | None = "c0d1e2f3a4b6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column("join_question", sa.String(length=200), nullable=False, server_default=""),
    )
    op.add_column(
        "join_requests",
        sa.Column("question", sa.String(length=200), nullable=False, server_default=""),
    )
    op.add_column(
        "join_requests",
        sa.Column("answer", sa.String(length=500), nullable=False, server_default=""),
    )


def downgrade() -> None:
    op.drop_column("join_requests", "answer")
    op.drop_column("join_requests", "question")
    op.drop_column("servers", "join_question")

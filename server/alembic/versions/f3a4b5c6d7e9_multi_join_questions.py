"""multiple join questions and answers"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "f3a4b5c6d7e9"
down_revision: str | Sequence[str] | None = "e2f3a4b5c6d8"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column("join_questions", sa.JSON(), nullable=False, server_default="[]"),
    )
    op.add_column(
        "join_requests",
        sa.Column("questions", sa.JSON(), nullable=False, server_default="[]"),
    )
    op.add_column(
        "join_requests",
        sa.Column("answers", sa.JSON(), nullable=False, server_default="[]"),
    )


def downgrade() -> None:
    op.drop_column("join_requests", "answers")
    op.drop_column("join_requests", "questions")
    op.drop_column("servers", "join_questions")

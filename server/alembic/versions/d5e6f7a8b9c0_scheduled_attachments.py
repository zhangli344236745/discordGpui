"""scheduled message attachments"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "d5e6f7a8b9c0"
down_revision: str | Sequence[str] | None = "c4f5a6b7c8d9"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "scheduled_messages",
        sa.Column("attachment_ids", sa.JSON(), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("scheduled_messages", "attachment_ids")

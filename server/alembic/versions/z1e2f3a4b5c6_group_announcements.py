"""group announcements"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "z1e2f3a4b5c6"
down_revision: str | Sequence[str] | None = "y1d2e3f4a5b6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "group_dms",
        sa.Column("announcement", sa.Text(), nullable=False, server_default=""),
    )
    op.add_column(
        "group_dms",
        sa.Column("announcement_by", sa.String(24), nullable=True),
    )
    op.add_column(
        "group_dms",
        sa.Column(
            "announcement_updated_at", sa.DateTime(timezone=True), nullable=True
        ),
    )


def downgrade() -> None:
    op.drop_column("group_dms", "announcement_updated_at")
    op.drop_column("group_dms", "announcement_by")
    op.drop_column("group_dms", "announcement")

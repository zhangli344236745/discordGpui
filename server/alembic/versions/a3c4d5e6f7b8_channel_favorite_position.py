"""channel favorite position"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "a3c4d5e6f7b8"
down_revision: str | Sequence[str] | None = "f2b3c4d5e6a7"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "channel_favorites",
        sa.Column("position", sa.Integer(), nullable=False, server_default="0"),
    )


def downgrade() -> None:
    op.drop_column("channel_favorites", "position")

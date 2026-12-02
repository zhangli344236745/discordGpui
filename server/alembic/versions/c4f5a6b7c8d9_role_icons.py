"""role icons"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "c4f5a6b7c8d9"
down_revision: str | Sequence[str] | None = "b3e4c5d6e7f8"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "roles",
        sa.Column("icon", sa.String(32), nullable=False, server_default=""),
    )


def downgrade() -> None:
    op.drop_column("roles", "icon")

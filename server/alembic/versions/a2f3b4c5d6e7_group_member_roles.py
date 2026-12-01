"""group member roles"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "a2f3b4c5d6e7"
down_revision: str | Sequence[str] | None = "z1e2f3a4b5c6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "group_dm_members",
        sa.Column("role", sa.String(16), nullable=False, server_default="member"),
    )


def downgrade() -> None:
    op.drop_column("group_dm_members", "role")

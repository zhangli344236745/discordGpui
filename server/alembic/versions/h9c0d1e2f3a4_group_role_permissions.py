"""group role permissions"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "h9c0d1e2f3a4"
down_revision: str | Sequence[str] | None = "g8b9c0d1e2f3"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    for name in ("can_manage_members", "can_edit_info"):
        op.add_column(
            "group_roles",
            sa.Column(name, sa.Boolean(), nullable=False, server_default=sa.false()),
        )


def downgrade() -> None:
    op.drop_column("group_roles", "can_edit_info")
    op.drop_column("group_roles", "can_manage_members")

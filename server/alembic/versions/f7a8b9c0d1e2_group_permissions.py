"""group permission toggles"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "f7a8b9c0d1e2"
down_revision: str | Sequence[str] | None = "e6f7a8b9c0d1"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    for name in (
        "admin_can_manage_members",
        "admin_can_edit_info",
        "members_can_add",
    ):
        op.add_column(
            "group_dms",
            sa.Column(name, sa.Boolean(), nullable=False, server_default=sa.true()),
        )


def downgrade() -> None:
    op.drop_column("group_dms", "members_can_add")
    op.drop_column("group_dms", "admin_can_edit_info")
    op.drop_column("group_dms", "admin_can_manage_members")

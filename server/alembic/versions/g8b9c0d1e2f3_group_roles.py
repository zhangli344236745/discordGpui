"""group custom roles"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "g8b9c0d1e2f3"
down_revision: str | Sequence[str] | None = "f7a8b9c0d1e2"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "group_roles",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "group_id",
            sa.String(24),
            sa.ForeignKey("group_dms.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("name", sa.String(20), nullable=False),
        sa.Column("color", sa.Integer(), nullable=False),
        sa.Column("position", sa.Integer(), nullable=False, server_default="0"),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_group_roles_group_id", "group_roles", ["group_id"])
    op.add_column(
        "group_dm_members",
        sa.Column("group_role_id", sa.String(24), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("group_dm_members", "group_role_id")
    op.drop_index("ix_group_roles_group_id", table_name="group_roles")
    op.drop_table("group_roles")

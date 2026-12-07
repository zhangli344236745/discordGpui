"""permission change audit"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "t2c3d4e5f6a7"
down_revision: str | Sequence[str] | None = "s1b2c3d4e5f6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "permission_changes",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("actor_id", sa.String(24), sa.ForeignKey("users.id"), nullable=False),
        sa.Column("scope", sa.String(8), nullable=False),
        sa.Column(
            "channel_id",
            sa.String(24),
            sa.ForeignKey("channels.id", ondelete="SET NULL"),
            nullable=True,
        ),
        sa.Column("changes", sa.JSON(), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_permission_changes_server_id", "permission_changes", ["server_id"])


def downgrade() -> None:
    op.drop_index("ix_permission_changes_server_id", table_name="permission_changes")
    op.drop_table("permission_changes")

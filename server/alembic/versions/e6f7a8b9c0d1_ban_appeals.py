"""ban appeals"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "e6f7a8b9c0d1"
down_revision: str | Sequence[str] | None = "d5e6f7a8b9c0"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "ban_appeals",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "user_id",
            sa.String(24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("reason", sa.Text(), nullable=False),
        sa.Column("status", sa.String(16), nullable=False, server_default="pending"),
        sa.Column("reviewed_by", sa.String(24), nullable=True),
        sa.Column("review_note", sa.Text(), nullable=False, server_default=""),
        sa.Column("reviewed_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_ban_appeals_server_id", "ban_appeals", ["server_id"])
    op.create_index("ix_ban_appeals_user_id", "ban_appeals", ["user_id"])
    op.create_index(
        "ix_ban_appeals_server_status",
        "ban_appeals",
        ["server_id", "status", "created_at"],
    )


def downgrade() -> None:
    op.drop_index("ix_ban_appeals_server_status", table_name="ban_appeals")
    op.drop_index("ix_ban_appeals_user_id", table_name="ban_appeals")
    op.drop_index("ix_ban_appeals_server_id", table_name="ban_appeals")
    op.drop_table("ban_appeals")

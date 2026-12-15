"""server join approval and join requests"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "d6e7f8a9b0c1"
down_revision: str | Sequence[str] | None = "c5d6e7f8a9b0"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column("join_approval", sa.Boolean(), nullable=False, server_default=sa.false()),
    )
    op.create_table(
        "join_requests",
        sa.Column("id", sa.String(length=24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(length=24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "user_id",
            sa.String(length=24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("status", sa.String(length=16), nullable=False, server_default="pending"),
        sa.Column(
            "created_at", sa.DateTime(timezone=True), nullable=False, server_default=sa.func.now()
        ),
    )
    op.create_index("ix_join_requests_server_id", "join_requests", ["server_id"])
    op.create_index("ix_join_requests_user_id", "join_requests", ["user_id"])
    op.create_index(
        "uq_join_requests_server_user",
        "join_requests",
        ["server_id", "user_id"],
        unique=True,
    )


def downgrade() -> None:
    op.drop_index("uq_join_requests_server_user", table_name="join_requests")
    op.drop_index("ix_join_requests_user_id", table_name="join_requests")
    op.drop_index("ix_join_requests_server_id", table_name="join_requests")
    op.drop_table("join_requests")
    op.drop_column("servers", "join_approval")

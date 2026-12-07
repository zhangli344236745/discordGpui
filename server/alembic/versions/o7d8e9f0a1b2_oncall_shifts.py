"""oncall shifts"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "o7d8e9f0a1b2"
down_revision: str | Sequence[str] | None = "n6c7d8e9f0a1"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "server_oncall_shifts",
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
        sa.Column("starts_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("ends_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("note", sa.String(200), nullable=False, server_default=""),
        sa.Column("created_by", sa.String(24), sa.ForeignKey("users.id"), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index(
        "ix_server_oncall_shifts_server_id", "server_oncall_shifts", ["server_id"]
    )
    op.create_index(
        "ix_server_oncall_shifts_user_id", "server_oncall_shifts", ["user_id"]
    )
    op.create_index(
        "ix_server_oncall_shifts_server_time",
        "server_oncall_shifts",
        ["server_id", "starts_at", "ends_at"],
    )


def downgrade() -> None:
    op.drop_index(
        "ix_server_oncall_shifts_server_time", table_name="server_oncall_shifts"
    )
    op.drop_index("ix_server_oncall_shifts_user_id", table_name="server_oncall_shifts")
    op.drop_index(
        "ix_server_oncall_shifts_server_id", table_name="server_oncall_shifts"
    )
    op.drop_table("server_oncall_shifts")

"""event subscriptions"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "i1d2e3f4a5b6"
down_revision: str | Sequence[str] | None = "h9c0d1e2f3a4"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "event_subscriptions",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("url", sa.String(500), nullable=False),
        sa.Column("secret", sa.String(128), nullable=False),
        sa.Column("events", sa.JSON(), nullable=True),
        sa.Column("active", sa.Boolean(), nullable=False, server_default=sa.true()),
        sa.Column("created_by", sa.String(24), sa.ForeignKey("users.id"), nullable=False),
        sa.Column("last_event_id", sa.String(24), nullable=True),
        sa.Column("last_status", sa.Integer(), nullable=True),
        sa.Column("last_error", sa.Text(), nullable=False, server_default=""),
        sa.Column("last_delivery_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_event_subscriptions_server_id", "event_subscriptions", ["server_id"])
    op.create_index(
        "ix_event_subscriptions_server_active",
        "event_subscriptions",
        ["server_id", "active"],
    )


def downgrade() -> None:
    op.drop_index("ix_event_subscriptions_server_active", table_name="event_subscriptions")
    op.drop_index("ix_event_subscriptions_server_id", table_name="event_subscriptions")
    op.drop_table("event_subscriptions")

"""automod holidays and on-call"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "n6c7d8e9f0a1"
down_revision: str | Sequence[str] | None = "m5b6c7d8e9f0"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    with op.batch_alter_table("servers") as batch:
        batch.add_column(sa.Column("oncall_user_id", sa.String(24), nullable=True))
        batch.add_column(
            sa.Column("oncall_note", sa.String(200), nullable=False, server_default="")
        )
    op.create_table(
        "automod_holidays",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("date", sa.String(10), nullable=False),
        sa.Column("name", sa.String(64), nullable=False, server_default=""),
        sa.Column("created_by", sa.String(24), sa.ForeignKey("users.id"), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_automod_holidays_server_id", "automod_holidays", ["server_id"])
    op.create_index(
        "uq_automod_holidays_server_date",
        "automod_holidays",
        ["server_id", "date"],
        unique=True,
    )


def downgrade() -> None:
    op.drop_index("uq_automod_holidays_server_date", table_name="automod_holidays")
    op.drop_index("ix_automod_holidays_server_id", table_name="automod_holidays")
    op.drop_table("automod_holidays")
    with op.batch_alter_table("servers") as batch:
        batch.drop_column("oncall_note")
        batch.drop_column("oncall_user_id")

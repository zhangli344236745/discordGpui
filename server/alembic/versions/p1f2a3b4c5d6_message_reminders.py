"""message reminders"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "p1f2a3b4c5d6"
down_revision: str | Sequence[str] | None = "o1e2f3a4b5c6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "message_reminders",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column(
            "user_id",
            sa.String(),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("kind", sa.String(8), nullable=False),
        sa.Column("message_id", sa.String(24), nullable=False),
        sa.Column("scope_id", sa.String(24), nullable=False),
        sa.Column("title", sa.String(190), nullable=False, server_default=""),
        sa.Column("body", sa.Text(), nullable=False, server_default=""),
        sa.Column("remind_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("sent_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column("canceled_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column(
            "created_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )
    op.create_index(
        "ix_message_reminders_user_id", "message_reminders", ["user_id"]
    )
    op.create_index(
        "ix_message_reminders_remind_at", "message_reminders", ["remind_at"]
    )
    op.create_index(
        "ix_message_reminders_user_at",
        "message_reminders",
        ["user_id", "remind_at"],
    )


def downgrade() -> None:
    op.drop_index("ix_message_reminders_user_at", table_name="message_reminders")
    op.drop_index("ix_message_reminders_remind_at", table_name="message_reminders")
    op.drop_index("ix_message_reminders_user_id", table_name="message_reminders")
    op.drop_table("message_reminders")

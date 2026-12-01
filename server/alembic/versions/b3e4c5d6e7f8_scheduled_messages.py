"""scheduled messages"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "b3e4c5d6e7f8"
down_revision: str | Sequence[str] | None = "a2f3b4c5d6e7"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "scheduled_messages",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "author_id",
            sa.String(24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("scope_type", sa.String(16), nullable=False),
        sa.Column("scope_id", sa.String(24), nullable=False),
        sa.Column("content", sa.Text(), nullable=False),
        sa.Column("send_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column(
            "status", sa.String(16), nullable=False, server_default="pending"
        ),
        sa.Column("error", sa.Text(), nullable=False, server_default=""),
        sa.Column("sent_message_id", sa.String(24), nullable=True),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index(
        "ix_scheduled_messages_author_id", "scheduled_messages", ["author_id"]
    )
    op.create_index(
        "ix_scheduled_messages_status_at",
        "scheduled_messages",
        ["status", "send_at"],
    )
    op.create_index(
        "ix_scheduled_messages_scope",
        "scheduled_messages",
        ["scope_type", "scope_id", "author_id"],
    )


def downgrade() -> None:
    op.drop_index("ix_scheduled_messages_scope", table_name="scheduled_messages")
    op.drop_index("ix_scheduled_messages_status_at", table_name="scheduled_messages")
    op.drop_index("ix_scheduled_messages_author_id", table_name="scheduled_messages")
    op.drop_table("scheduled_messages")

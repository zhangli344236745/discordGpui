"""group dm message edits"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "l1a2b3c4d5e6"
down_revision: str | Sequence[str] | None = "k1f2a3b4c5d6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "group_dm_message_edits",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column(
            "message_id",
            sa.String(),
            sa.ForeignKey("group_dm_messages.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("content", sa.Text(), nullable=False),
        sa.Column(
            "edited_by", sa.String(), sa.ForeignKey("users.id"), nullable=False
        ),
        sa.Column(
            "created_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )
    op.create_index(
        "ix_group_dm_message_edits_message_id",
        "group_dm_message_edits",
        ["message_id"],
    )


def downgrade() -> None:
    op.drop_index(
        "ix_group_dm_message_edits_message_id", table_name="group_dm_message_edits"
    )
    op.drop_table("group_dm_message_edits")

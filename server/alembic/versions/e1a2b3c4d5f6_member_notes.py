"""member moderation notes"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "e1a2b3c4d5f6"
down_revision: str | Sequence[str] | None = "d0f1a2b3c4e5"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "member_notes",
        sa.Column("id", sa.String(length=24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(length=24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "target_id",
            sa.String(length=24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "author_id",
            sa.String(length=24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("content", sa.String(length=500), nullable=False),
        sa.Column(
            "created_at", sa.DateTime(timezone=True), nullable=False, server_default=sa.func.now()
        ),
    )
    op.create_index("ix_member_notes_server_id", "member_notes", ["server_id"])
    op.create_index("ix_member_notes_target_id", "member_notes", ["target_id"])


def downgrade() -> None:
    op.drop_index("ix_member_notes_target_id", table_name="member_notes")
    op.drop_index("ix_member_notes_server_id", table_name="member_notes")
    op.drop_table("member_notes")

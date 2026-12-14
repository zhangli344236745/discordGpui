"""friend notes"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "b8d9e0f1a2c3"
down_revision: str | Sequence[str] | None = "a7c8d9e0f1b2"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "friend_notes",
        sa.Column("user_id", sa.String(length=24), nullable=False),
        sa.Column("friend_id", sa.String(length=24), nullable=False),
        sa.Column("note", sa.String(length=256), nullable=False, server_default=""),
        sa.Column(
            "updated_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
        sa.ForeignKeyConstraint(["user_id"], ["users.id"], ondelete="CASCADE"),
        sa.ForeignKeyConstraint(["friend_id"], ["users.id"], ondelete="CASCADE"),
        sa.PrimaryKeyConstraint("user_id", "friend_id"),
    )


def downgrade() -> None:
    op.drop_table("friend_notes")

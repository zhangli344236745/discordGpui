"""user server folders"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "a7c8d9e0f1b2"
down_revision: str | Sequence[str] | None = "f5a6b7c8d9e0"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "server_folders",
        sa.Column("id", sa.String(length=24), primary_key=True),
        sa.Column(
            "user_id",
            sa.String(length=24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("name", sa.String(length=32), nullable=False, server_default=""),
        sa.Column(
            "collapsed", sa.Boolean(), nullable=False, server_default=sa.false()
        ),
        sa.Column("position", sa.Integer(), nullable=False, server_default="0"),
        sa.Column("server_ids", sa.JSON(), nullable=False, server_default="[]"),
        sa.Column(
            "created_at", sa.DateTime(timezone=True), nullable=False, server_default=sa.func.now()
        ),
    )
    op.create_index(
        "ix_server_folders_user_id", "server_folders", ["user_id"], unique=False
    )


def downgrade() -> None:
    op.drop_index("ix_server_folders_user_id", table_name="server_folders")
    op.drop_table("server_folders")

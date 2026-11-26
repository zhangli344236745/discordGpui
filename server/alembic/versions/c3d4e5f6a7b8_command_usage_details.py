"""command usage details

Revision ID: c3d4e5f6a7b8
Revises: b2c3d4e5f6a7
Create Date: 2026-11-26 18:30:00.000000

"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

# revision identifiers, used by Alembic.
revision: str = "c3d4e5f6a7b8"
down_revision: str | Sequence[str] | None = "b2c3d4e5f6a7"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "command_usages",
        sa.Column("id", sa.String(length=24), nullable=False),
        sa.Column("server_id", sa.String(length=24), nullable=False),
        sa.Column("command_id", sa.String(length=24), nullable=True),
        sa.Column("command_name", sa.String(length=32), nullable=False),
        sa.Column("user_id", sa.String(length=24), nullable=False),
        sa.Column("channel_id", sa.String(length=24), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["server_id"], ["servers.id"], ondelete="CASCADE"),
        sa.ForeignKeyConstraint(["command_id"], ["slash_commands.id"], ondelete="CASCADE"),
        sa.ForeignKeyConstraint(["user_id"], ["users.id"], ondelete="CASCADE"),
        sa.ForeignKeyConstraint(["channel_id"], ["channels.id"], ondelete="CASCADE"),
        sa.PrimaryKeyConstraint("id"),
    )
    op.create_index("ix_command_usages_server_id", "command_usages", ["server_id"])
    op.create_index("ix_command_usages_command_id", "command_usages", ["command_id"])
    op.create_index("ix_command_usages_command_name", "command_usages", ["command_name"])
    op.create_index("ix_command_usages_user_id", "command_usages", ["user_id"])
    op.create_index("ix_command_usages_channel_id", "command_usages", ["channel_id"])
    op.create_index(
        "ix_command_usages_server_name", "command_usages", ["server_id", "command_name"]
    )


def downgrade() -> None:
    op.drop_index("ix_command_usages_server_name", table_name="command_usages")
    op.drop_index("ix_command_usages_channel_id", table_name="command_usages")
    op.drop_index("ix_command_usages_user_id", table_name="command_usages")
    op.drop_index("ix_command_usages_command_name", table_name="command_usages")
    op.drop_index("ix_command_usages_command_id", table_name="command_usages")
    op.drop_index("ix_command_usages_server_id", table_name="command_usages")
    op.drop_table("command_usages")

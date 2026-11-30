"""group dms"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "g7b8c9d0e1f2"
down_revision: str | Sequence[str] | None = "f6a7b8c9d0e1"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "group_dms",
        sa.Column("id", sa.String(length=24), nullable=False),
        sa.Column("name", sa.String(length=100), nullable=False),
        sa.Column("owner_id", sa.String(length=24), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["owner_id"], ["users.id"], ondelete="CASCADE"),
        sa.PrimaryKeyConstraint("id"),
    )
    op.create_table(
        "group_dm_members",
        sa.Column("group_id", sa.String(length=24), nullable=False),
        sa.Column("user_id", sa.String(length=24), nullable=False),
        sa.Column("joined_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("last_read_message_id", sa.String(length=24), nullable=True),
        sa.ForeignKeyConstraint(["group_id"], ["group_dms.id"], ondelete="CASCADE"),
        sa.ForeignKeyConstraint(["user_id"], ["users.id"], ondelete="CASCADE"),
        sa.PrimaryKeyConstraint("group_id", "user_id"),
    )
    op.create_table(
        "group_dm_messages",
        sa.Column("id", sa.String(length=24), nullable=False),
        sa.Column("group_id", sa.String(length=24), nullable=False),
        sa.Column("author_id", sa.String(length=24), nullable=False),
        sa.Column("content", sa.Text(), nullable=False),
        sa.Column("reply_to", sa.String(length=24), nullable=True),
        sa.Column("msg_type", sa.String(length=16), nullable=False),
        sa.Column("payload", sa.JSON(), nullable=True),
        sa.Column("edited_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column("deleted_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column("version", sa.Integer(), nullable=False),
        sa.Column("client_nonce", sa.String(length=64), nullable=True),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["author_id"], ["users.id"], ondelete="CASCADE"),
        sa.ForeignKeyConstraint(["group_id"], ["group_dms.id"], ondelete="CASCADE"),
        sa.PrimaryKeyConstraint("id"),
    )
    op.create_index("ix_group_dm_messages_group_id", "group_dm_messages", ["group_id"])
    op.create_index("ix_group_dm_messages_author_id", "group_dm_messages", ["author_id"])
    op.create_index(
        "ix_group_dm_messages_group_id_desc", "group_dm_messages", ["group_id", "id"]
    )
    op.create_index(
        "ux_group_dm_messages_nonce", "group_dm_messages", ["client_nonce"], unique=True
    )


def downgrade() -> None:
    op.drop_index("ux_group_dm_messages_nonce", table_name="group_dm_messages")
    op.drop_index("ix_group_dm_messages_group_id_desc", table_name="group_dm_messages")
    op.drop_index("ix_group_dm_messages_author_id", table_name="group_dm_messages")
    op.drop_index("ix_group_dm_messages_group_id", table_name="group_dm_messages")
    op.drop_table("group_dm_messages")
    op.drop_table("group_dm_members")
    op.drop_table("group_dms")

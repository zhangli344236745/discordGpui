"""stage channels"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "x1c2d3e4f5a6"
down_revision: str | Sequence[str] | None = "w1b2c3d4e5f6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "stage_instances",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column(
            "channel_id",
            sa.String(),
            sa.ForeignKey("channels.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "server_id",
            sa.String(),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("topic", sa.String(200), nullable=False, server_default=""),
        sa.Column("state", sa.String(16), nullable=False, server_default="live"),
        sa.Column(
            "started_by", sa.String(), sa.ForeignKey("users.id"), nullable=False
        ),
        sa.Column("ended_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column(
            "created_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )
    op.create_index(
        "ix_stage_instances_channel_id", "stage_instances", ["channel_id"]
    )
    op.create_index(
        "ix_stage_instances_server_id", "stage_instances", ["server_id"]
    )
    op.create_table(
        "stage_members",
        sa.Column(
            "stage_id",
            sa.String(),
            sa.ForeignKey("stage_instances.id", ondelete="CASCADE"),
            primary_key=True,
        ),
        sa.Column(
            "user_id",
            sa.String(),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            primary_key=True,
        ),
        sa.Column("role", sa.String(16), nullable=False, server_default="audience"),
        sa.Column(
            "joined_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )


def downgrade() -> None:
    op.drop_table("stage_members")
    op.drop_index("ix_stage_instances_server_id", table_name="stage_instances")
    op.drop_index("ix_stage_instances_channel_id", table_name="stage_instances")
    op.drop_table("stage_instances")

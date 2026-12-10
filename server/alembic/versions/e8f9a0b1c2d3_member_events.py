"""member join/leave events"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "e8f9a0b1c2d3"
down_revision: str | Sequence[str] | None = "d7e8f9a0b1c2"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "member_events",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "user_id",
            sa.String(24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("kind", sa.String(8), nullable=False),
        sa.Column("source", sa.String(16), nullable=False, server_default=""),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_member_events_server_id", "member_events", ["server_id"])
    op.create_index("ix_member_events_user_id", "member_events", ["user_id"])
    op.create_index(
        "ix_member_events_server_created",
        "member_events",
        ["server_id", "created_at"],
    )


def downgrade() -> None:
    op.drop_index("ix_member_events_server_created", table_name="member_events")
    op.drop_index("ix_member_events_user_id", table_name="member_events")
    op.drop_index("ix_member_events_server_id", table_name="member_events")
    op.drop_table("member_events")

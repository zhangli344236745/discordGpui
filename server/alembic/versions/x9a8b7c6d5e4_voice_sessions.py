"""voice sessions"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "x9a8b7c6d5e4"
down_revision: str | Sequence[str] | None = "w5f6a7b8c9d0"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "voice_sessions",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "channel_id",
            sa.String(24),
            sa.ForeignKey("channels.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "user_id",
            sa.String(24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("joined_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("left_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("duration_secs", sa.Integer(), nullable=False, server_default="0"),
    )
    op.create_index("ix_voice_sessions_server_left", "voice_sessions", ["server_id", "left_at"])
    op.create_index("ix_voice_sessions_channel", "voice_sessions", ["channel_id"])
    op.create_index("ix_voice_sessions_user", "voice_sessions", ["user_id"])


def downgrade() -> None:
    op.drop_index("ix_voice_sessions_user", table_name="voice_sessions")
    op.drop_index("ix_voice_sessions_channel", table_name="voice_sessions")
    op.drop_index("ix_voice_sessions_server_left", table_name="voice_sessions")
    op.drop_table("voice_sessions")

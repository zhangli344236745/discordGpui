"""soundboard sounds"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "q1b2c3d4e5f6"
down_revision: str | Sequence[str] | None = "p1f2a3b4c5d6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "soundboard_sounds",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("name", sa.String(32), nullable=False),
        sa.Column(
            "attachment_id",
            sa.String(),
            sa.ForeignKey("attachments.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "uploader_id",
            sa.String(),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "created_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )
    op.create_index(
        "ix_soundboard_sounds_server_id", "soundboard_sounds", ["server_id"]
    )
    op.create_index(
        "ux_soundboard_server_name",
        "soundboard_sounds",
        ["server_id", "name"],
        unique=True,
    )


def downgrade() -> None:
    op.drop_index("ux_soundboard_server_name", table_name="soundboard_sounds")
    op.drop_index("ix_soundboard_sounds_server_id", table_name="soundboard_sounds")
    op.drop_table("soundboard_sounds")

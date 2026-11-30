"""invite uses analytics"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "s1d2e3f4a5b6"
down_revision: str | Sequence[str] | None = "r1c2d3e4f5a6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "invite_uses",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column(
            "invite_code",
            sa.String(16),
            sa.ForeignKey("invites.code", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "server_id",
            sa.String(),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "user_id",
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
    op.create_index("ix_invite_uses_invite_code", "invite_uses", ["invite_code"])
    op.create_index("ix_invite_uses_server_id", "invite_uses", ["server_id"])
    op.create_index("ix_invite_uses_user_id", "invite_uses", ["user_id"])


def downgrade() -> None:
    op.drop_index("ix_invite_uses_user_id", table_name="invite_uses")
    op.drop_index("ix_invite_uses_server_id", table_name="invite_uses")
    op.drop_index("ix_invite_uses_invite_code", table_name="invite_uses")
    op.drop_table("invite_uses")

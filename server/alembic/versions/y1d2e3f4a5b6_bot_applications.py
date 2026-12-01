"""bot applications"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "y1d2e3f4a5b6"
down_revision: str | Sequence[str] | None = "x1c2d3e4f5a6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "bot_applications",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column(
            "owner_id",
            sa.String(),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "bot_user_id",
            sa.String(),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("name", sa.String(48), nullable=False),
        sa.Column("description", sa.String(400), nullable=False, server_default=""),
        sa.Column("icon_color", sa.Integer(), nullable=False, server_default="5793266"),
        sa.Column("client_id", sa.String(24), nullable=False),
        sa.Column("client_secret_hash", sa.String(128), nullable=False),
        sa.Column("published", sa.Boolean(), nullable=False, server_default=sa.false()),
        sa.Column(
            "created_at",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )
    op.create_index(
        "ix_bot_applications_owner_id", "bot_applications", ["owner_id"]
    )
    op.create_index(
        "ix_bot_applications_bot_user_id", "bot_applications", ["bot_user_id"]
    )
    op.create_index(
        "ix_bot_applications_client_id",
        "bot_applications",
        ["client_id"],
        unique=True,
    )
    op.add_column(
        "bot_tokens",
        sa.Column("app_id", sa.String(), nullable=True),
    )
    op.create_index("ix_bot_tokens_app_id", "bot_tokens", ["app_id"])


def downgrade() -> None:
    op.drop_index("ix_bot_tokens_app_id", table_name="bot_tokens")
    op.drop_column("bot_tokens", "app_id")
    op.drop_index("ix_bot_applications_client_id", table_name="bot_applications")
    op.drop_index(
        "ix_bot_applications_bot_user_id", table_name="bot_applications"
    )
    op.drop_index("ix_bot_applications_owner_id", table_name="bot_applications")
    op.drop_table("bot_applications")

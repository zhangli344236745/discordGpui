"""bot app ratings"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "m5b6c7d8e9f0"
down_revision: str | Sequence[str] | None = "l4a5b6c7d8e9"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "bot_app_ratings",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "app_id",
            sa.String(24),
            sa.ForeignKey("bot_applications.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "user_id",
            sa.String(24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("rating", sa.Integer(), nullable=False),
        sa.Column("comment", sa.String(300), nullable=False, server_default=""),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("updated_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_bot_app_ratings_app_id", "bot_app_ratings", ["app_id"])
    op.create_index("ix_bot_app_ratings_user_id", "bot_app_ratings", ["user_id"])
    op.create_index(
        "uq_bot_app_ratings_app_user",
        "bot_app_ratings",
        ["app_id", "user_id"],
        unique=True,
    )


def downgrade() -> None:
    op.drop_index("uq_bot_app_ratings_app_user", table_name="bot_app_ratings")
    op.drop_index("ix_bot_app_ratings_user_id", table_name="bot_app_ratings")
    op.drop_index("ix_bot_app_ratings_app_id", table_name="bot_app_ratings")
    op.drop_table("bot_app_ratings")

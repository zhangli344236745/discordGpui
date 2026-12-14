"""user translation target"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "e4f5a6b7c8d9"
down_revision: str | Sequence[str] | None = "d3e4f5a6b7c8"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "user_settings",
        sa.Column(
            "translation_target",
            sa.String(8),
            nullable=False,
            server_default="",
        ),
    )


def downgrade() -> None:
    op.drop_column("user_settings", "translation_target")

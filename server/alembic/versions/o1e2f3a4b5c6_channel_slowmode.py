"""channel slowmode"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "o1e2f3a4b5c6"
down_revision: str | Sequence[str] | None = "n1c2d3e4f5a6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "channels",
        sa.Column(
            "slowmode_seconds", sa.Integer(), nullable=False, server_default="0"
        ),
    )


def downgrade() -> None:
    op.drop_column("channels", "slowmode_seconds")

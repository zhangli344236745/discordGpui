"""server discovery tags"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "r1c2d3e4f5a6"
down_revision: str | Sequence[str] | None = "q1b2c3d4e5f6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column(
            "tags", sa.JSON(), nullable=False, server_default=sa.text("'[]'")
        ),
    )


def downgrade() -> None:
    op.drop_column("servers", "tags")

"""user custom status"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "n1c2d3e4f5a6"
down_revision: str | Sequence[str] | None = "m1b2c3d4e5f6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "users",
        sa.Column(
            "custom_status", sa.String(128), nullable=False, server_default=""
        ),
    )


def downgrade() -> None:
    op.drop_column("users", "custom_status")

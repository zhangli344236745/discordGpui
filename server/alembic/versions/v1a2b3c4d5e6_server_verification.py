"""server verification level"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "v1a2b3c4d5e6"
down_revision: str | Sequence[str] | None = "u1f2a3b4c5d6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column(
            "verification_level", sa.Integer(), nullable=False, server_default="0"
        ),
    )


def downgrade() -> None:
    op.drop_column("servers", "verification_level")

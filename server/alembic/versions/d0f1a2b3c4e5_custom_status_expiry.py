"""custom status expiry"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "d0f1a2b3c4e5"
down_revision: str | Sequence[str] | None = "c9e0f1a2b3d4"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "users",
        sa.Column("custom_status_expires_at", sa.DateTime(timezone=True), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("users", "custom_status_expires_at")

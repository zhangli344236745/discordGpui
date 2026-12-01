"""member timeout"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "w1b2c3d4e5f6"
down_revision: str | Sequence[str] | None = "v1a2b3c4d5e6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "server_members",
        sa.Column("timeout_until", sa.DateTime(timezone=True), nullable=True),
    )
    op.add_column(
        "server_members",
        sa.Column(
            "timeout_reason", sa.String(200), nullable=False, server_default=""
        ),
    )
    op.add_column(
        "server_members", sa.Column("timeout_by", sa.String(24), nullable=True)
    )


def downgrade() -> None:
    op.drop_column("server_members", "timeout_by")
    op.drop_column("server_members", "timeout_reason")
    op.drop_column("server_members", "timeout_until")

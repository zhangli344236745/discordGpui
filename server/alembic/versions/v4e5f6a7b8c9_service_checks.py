"""service checks"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "v4e5f6a7b8c9"
down_revision: str | Sequence[str] | None = "u3d4e5f6a7b8"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "service_checks",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column("component", sa.String(24), nullable=False),
        sa.Column("status", sa.String(16), nullable=False),
        sa.Column("checked_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_service_checks_component", "service_checks", ["component"])
    op.create_index("ix_service_checks_checked_at", "service_checks", ["checked_at"])


def downgrade() -> None:
    op.drop_index("ix_service_checks_checked_at", table_name="service_checks")
    op.drop_index("ix_service_checks_component", table_name="service_checks")
    op.drop_table("service_checks")

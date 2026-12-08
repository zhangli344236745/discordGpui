"""service incidents"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "w5f6a7b8c9d0"
down_revision: str | Sequence[str] | None = "v4e5f6a7b8c9"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "service_incidents",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column("started_at", sa.DateTime(timezone=True), nullable=False),
        sa.Column("ended_at", sa.DateTime(timezone=True), nullable=True),
        sa.Column("detail", sa.Text(), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )


def downgrade() -> None:
    op.drop_table("service_incidents")

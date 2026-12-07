"""oncall handoff notifications"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "p8e9f0a1b2c3"
down_revision: str | Sequence[str] | None = "o7d8e9f0a1b2"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    with op.batch_alter_table("server_oncall_shifts") as batch:
        batch.add_column(
            sa.Column("start_notified_at", sa.DateTime(timezone=True), nullable=True)
        )
        batch.add_column(
            sa.Column("end_notified_at", sa.DateTime(timezone=True), nullable=True)
        )


def downgrade() -> None:
    with op.batch_alter_table("server_oncall_shifts") as batch:
        batch.drop_column("end_notified_at")
        batch.drop_column("start_notified_at")

"""server discovery review"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "r0a1b2c3d4e5"
down_revision: str | Sequence[str] | None = "q9f0a1b2c3d4"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    with op.batch_alter_table("servers") as batch:
        batch.add_column(
            sa.Column("discovery_status", sa.String(16), nullable=False, server_default="draft")
        )
        batch.add_column(
            sa.Column("discovery_note", sa.String(300), nullable=False, server_default="")
        )
        batch.add_column(
            sa.Column("discovery_submitted_at", sa.DateTime(timezone=True), nullable=True)
        )
        batch.add_column(
            sa.Column("discovery_reviewed_at", sa.DateTime(timezone=True), nullable=True)
        )
        batch.add_column(sa.Column("discovery_reviewed_by", sa.String(24), nullable=True))
    op.execute(
        "UPDATE servers SET discovery_status = 'approved', "
        "discovery_reviewed_at = created_at WHERE is_public = 1"
    )


def downgrade() -> None:
    with op.batch_alter_table("servers") as batch:
        batch.drop_column("discovery_reviewed_by")
        batch.drop_column("discovery_reviewed_at")
        batch.drop_column("discovery_submitted_at")
        batch.drop_column("discovery_note")
        batch.drop_column("discovery_status")

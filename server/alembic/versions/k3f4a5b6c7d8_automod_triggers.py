"""automod triggers"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "k3f4a5b6c7d8"
down_revision: str | Sequence[str] | None = "j2e3f4a5b6c7"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "automod_rules",
        sa.Column("trigger", sa.String(16), nullable=False, server_default="keyword"),
    )
    op.add_column("automod_rules", sa.Column("config", sa.JSON(), nullable=True))


def downgrade() -> None:
    with op.batch_alter_table("automod_rules") as batch:
        batch.drop_column("config")
        batch.drop_column("trigger")

"""oncall feed token"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "q9f0a1b2c3d4"
down_revision: str | Sequence[str] | None = "p8e9f0a1b2c3"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    with op.batch_alter_table("servers") as batch:
        batch.add_column(sa.Column("oncall_feed_token_hash", sa.String(128), nullable=True))


def downgrade() -> None:
    with op.batch_alter_table("servers") as batch:
        batch.drop_column("oncall_feed_token_hash")

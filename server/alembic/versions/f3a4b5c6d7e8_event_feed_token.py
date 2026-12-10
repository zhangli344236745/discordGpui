"""event ical feed token"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "f3a4b5c6d7e8"
down_revision: str | Sequence[str] | None = "e2f3a4b5c6d7"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column("event_feed_token_hash", sa.String(128), nullable=True),
    )


def downgrade() -> None:
    op.drop_column("servers", "event_feed_token_hash")

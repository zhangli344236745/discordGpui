"""group call participant muted"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "j1e2f3a4b5c6"
down_revision: str | Sequence[str] | None = "i9d0e1f2a3b4"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "group_call_participants",
        sa.Column("muted", sa.Boolean(), nullable=False, server_default=sa.false()),
    )


def downgrade() -> None:
    op.drop_column("group_call_participants", "muted")

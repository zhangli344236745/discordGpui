"""voice deafen state"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "b5c6d7e8f9ab"
down_revision: str | Sequence[str] | None = "a4b5c6d7e8fa"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "voice_participants",
        sa.Column(
            "deaf",
            sa.Boolean(),
            nullable=False,
            server_default=sa.false(),
        ),
    )
    op.add_column(
        "group_call_participants",
        sa.Column(
            "deaf",
            sa.Boolean(),
            nullable=False,
            server_default=sa.false(),
        ),
    )


def downgrade() -> None:
    op.drop_column("group_call_participants", "deaf")
    op.drop_column("voice_participants", "deaf")

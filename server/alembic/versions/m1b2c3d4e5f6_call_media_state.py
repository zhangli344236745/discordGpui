"""group call participant media state"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "m1b2c3d4e5f6"
down_revision: str | Sequence[str] | None = "l1a2b3c4d5e6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "group_call_participants",
        sa.Column("mic_on", sa.Boolean(), nullable=False, server_default=sa.true()),
    )
    op.add_column(
        "group_call_participants",
        sa.Column("camera_on", sa.Boolean(), nullable=False, server_default=sa.false()),
    )
    op.add_column(
        "group_call_participants",
        sa.Column("screen_on", sa.Boolean(), nullable=False, server_default=sa.false()),
    )


def downgrade() -> None:
    op.drop_column("group_call_participants", "screen_on")
    op.drop_column("group_call_participants", "camera_on")
    op.drop_column("group_call_participants", "mic_on")

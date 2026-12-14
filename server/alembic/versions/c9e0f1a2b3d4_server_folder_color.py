"""server folder color"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "c9e0f1a2b3d4"
down_revision: str | Sequence[str] | None = "b8d9e0f1a2c3"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "server_folders",
        sa.Column(
            "color", sa.Integer(), nullable=False, server_default=str(0x5865F2)
        ),
    )


def downgrade() -> None:
    op.drop_column("server_folders", "color")

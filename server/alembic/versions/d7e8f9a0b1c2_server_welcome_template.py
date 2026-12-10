"""server welcome message template"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "d7e8f9a0b1c2"
down_revision: str | Sequence[str] | None = "c6d7e8f9a0b1"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "servers",
        sa.Column(
            "welcome_message_template",
            sa.String(200),
            nullable=False,
            server_default="",
        ),
    )


def downgrade() -> None:
    op.drop_column("servers", "welcome_message_template")

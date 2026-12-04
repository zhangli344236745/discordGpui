"""app permissions"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "l4a5b6c7d8e9"
down_revision: str | Sequence[str] | None = "k3f4a5b6c7d8"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column("bot_applications", sa.Column("scopes", sa.JSON(), nullable=True))
    op.add_column("bot_applications", sa.Column("permissions", sa.JSON(), nullable=True))
    op.add_column("bot_tokens", sa.Column("permissions", sa.JSON(), nullable=True))
    # 旧应用默认 bot scope，避免升级后安装页出现空清单
    op.execute("UPDATE bot_applications SET scopes = '[\"bot\"]' WHERE scopes IS NULL")


def downgrade() -> None:
    with op.batch_alter_table("bot_tokens") as batch:
        batch.drop_column("permissions")
    with op.batch_alter_table("bot_applications") as batch:
        batch.drop_column("permissions")
        batch.drop_column("scopes")

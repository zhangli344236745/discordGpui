"""permission templates"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "u3d4e5f6a7b8"
down_revision: str | Sequence[str] | None = "t2c3d4e5f6a7"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "permission_templates",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "server_id",
            sa.String(24),
            sa.ForeignKey("servers.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("name", sa.String(64), nullable=False),
        sa.Column("version", sa.Integer(), nullable=False),
        sa.Column("template", sa.JSON(), nullable=False),
        sa.Column("created_by", sa.String(24), sa.ForeignKey("users.id"), nullable=False),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_permission_templates_server_id", "permission_templates", ["server_id"])
    op.create_index(
        "uq_permission_templates_server_name_version",
        "permission_templates",
        ["server_id", "name", "version"],
        unique=True,
    )


def downgrade() -> None:
    op.drop_index(
        "uq_permission_templates_server_name_version", table_name="permission_templates"
    )
    op.drop_index("ix_permission_templates_server_id", table_name="permission_templates")
    op.drop_table("permission_templates")

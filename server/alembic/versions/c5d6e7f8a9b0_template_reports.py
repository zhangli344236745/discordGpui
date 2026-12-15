"""template reports and visibility"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "c5d6e7f8a9b0"
down_revision: str | Sequence[str] | None = "b4c5d6e7f8a9"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.add_column(
        "server_templates",
        sa.Column("taken_down", sa.Boolean(), nullable=False, server_default=sa.false()),
    )
    op.create_table(
        "template_reports",
        sa.Column("id", sa.String(length=24), primary_key=True),
        sa.Column(
            "template_id",
            sa.String(length=24),
            sa.ForeignKey("server_templates.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "reporter_id",
            sa.String(length=24),
            sa.ForeignKey("users.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column("reason", sa.String(length=64), nullable=False, server_default=""),
        sa.Column("detail", sa.String(length=500), nullable=False, server_default=""),
        sa.Column("status", sa.String(length=16), nullable=False, server_default="pending"),
        sa.Column(
            "created_at", sa.DateTime(timezone=True), nullable=False, server_default=sa.func.now()
        ),
    )
    op.create_index("ix_template_reports_template_id", "template_reports", ["template_id"])
    op.create_index(
        "uq_template_reports_reporter",
        "template_reports",
        ["reporter_id", "template_id"],
        unique=True,
    )


def downgrade() -> None:
    op.drop_index("uq_template_reports_reporter", table_name="template_reports")
    op.drop_index("ix_template_reports_template_id", table_name="template_reports")
    op.drop_table("template_reports")
    op.drop_column("server_templates", "taken_down")

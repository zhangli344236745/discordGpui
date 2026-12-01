"""error event aggregation"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "u1f2a3b4c5d6"
down_revision: str | Sequence[str] | None = "t1e2f3a4b5c6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    op.create_table(
        "error_events",
        sa.Column("id", sa.String(), primary_key=True),
        sa.Column("fingerprint", sa.String(32), nullable=False),
        sa.Column("kind", sa.String(32), nullable=False, server_default="unhandled"),
        sa.Column("message", sa.Text(), nullable=False, server_default=""),
        sa.Column("path", sa.String(255), nullable=False, server_default=""),
        sa.Column("method", sa.String(16), nullable=False, server_default=""),
        sa.Column("status", sa.Integer(), nullable=False, server_default="500"),
        sa.Column("request_id", sa.String(64), nullable=False, server_default=""),
        sa.Column("trace_id", sa.String(64), nullable=False, server_default=""),
        sa.Column("count", sa.Integer(), nullable=False, server_default="1"),
        sa.Column(
            "first_seen",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
        sa.Column(
            "last_seen",
            sa.DateTime(timezone=True),
            nullable=False,
            server_default=sa.func.now(),
        ),
    )
    op.create_index(
        "ix_error_events_fingerprint", "error_events", ["fingerprint"], unique=True
    )


def downgrade() -> None:
    op.drop_index("ix_error_events_fingerprint", table_name="error_events")
    op.drop_table("error_events")

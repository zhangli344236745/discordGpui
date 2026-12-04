"""bot app review"""

from collections.abc import Sequence

import sqlalchemy as sa

from alembic import op

revision: str = "j2e3f4a5b6c7"
down_revision: str | Sequence[str] | None = "i1d2e3f4a5b6"
branch_labels: str | Sequence[str] | None = None
depends_on: str | Sequence[str] | None = None


def upgrade() -> None:
    with op.batch_alter_table("bot_applications") as batch:
        batch.add_column(
            sa.Column("category", sa.String(24), nullable=False, server_default="other")
        )
        batch.add_column(
            sa.Column("website_url", sa.String(200), nullable=False, server_default="")
        )
        batch.add_column(
            sa.Column("review_status", sa.String(16), nullable=False, server_default="draft")
        )
        batch.add_column(
            sa.Column("review_note", sa.String(300), nullable=False, server_default="")
        )
        batch.add_column(sa.Column("submitted_at", sa.DateTime(timezone=True), nullable=True))
        batch.add_column(sa.Column("reviewed_at", sa.DateTime(timezone=True), nullable=True))
        # SQLite 批量模式无法为匿名外键命名，这里只存 id；删除用户时由业务容错
        batch.add_column(sa.Column("reviewed_by", sa.String(24), nullable=True))
    # 已上架的旧应用视为审核通过，避免升级后从目录消失
    op.execute(
        "UPDATE bot_applications SET review_status = 'approved', "
        "reviewed_at = created_at WHERE published = 1"
    )
    op.create_table(
        "bot_app_reviews",
        sa.Column("id", sa.String(24), primary_key=True),
        sa.Column(
            "app_id",
            sa.String(24),
            sa.ForeignKey("bot_applications.id", ondelete="CASCADE"),
            nullable=False,
        ),
        sa.Column(
            "reviewer_id",
            sa.String(24),
            sa.ForeignKey("users.id", ondelete="SET NULL"),
            nullable=True,
        ),
        sa.Column("decision", sa.String(16), nullable=False),
        sa.Column("note", sa.String(300), nullable=False, server_default=""),
        sa.Column("created_at", sa.DateTime(timezone=True), nullable=False),
    )
    op.create_index("ix_bot_app_reviews_app_id", "bot_app_reviews", ["app_id"])


def downgrade() -> None:
    op.drop_index("ix_bot_app_reviews_app_id", table_name="bot_app_reviews")
    op.drop_table("bot_app_reviews")
    with op.batch_alter_table("bot_applications") as batch:
        batch.drop_column("reviewed_by")
        batch.drop_column("reviewed_at")
        batch.drop_column("submitted_at")
        batch.drop_column("review_note")
        batch.drop_column("review_status")
        batch.drop_column("website_url")
        batch.drop_column("category")

"""机器人与集成：Bot 令牌、Webhook、斜杠命令。

Bot 账号复用 users 表（is_bot=True），消息 / 成员接口无需特判；
Webhook 挂到一个频道并拥有自己的 bot 用户作为消息作者。
"""

from datetime import datetime

from sqlalchemy import JSON, BigInteger, Boolean, DateTime, ForeignKey, Index, Integer, String, Text
from sqlalchemy.orm import Mapped, mapped_column

from app.db import utcnow
from app.models.base import Base, CreatedAtMixin, IdMixin


class BotApplication(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "bot_applications"

    owner_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    bot_user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    name: Mapped[str] = mapped_column(String(48), nullable=False)
    description: Mapped[str] = mapped_column(String(400), default="", nullable=False)
    icon_color: Mapped[int] = mapped_column(Integer, default=0x5865F2, nullable=False)
    client_id: Mapped[str] = mapped_column(String(24), unique=True, nullable=False)
    client_secret_hash: Mapped[str] = mapped_column(String(128), nullable=False)
    published: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)
    # 应用目录：分类、官网、审核状态（draft/pending/approved/rejected）
    category: Mapped[str] = mapped_column(String(24), default="other", nullable=False)
    website_url: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    # 应用权限清单：安装时向服务器管理员展示，并记录到安装令牌
    scopes: Mapped[list[str] | None] = mapped_column(JSON, nullable=True)
    permissions: Mapped[list[str] | None] = mapped_column(JSON, nullable=True)
    review_status: Mapped[str] = mapped_column(String(16), default="draft", nullable=False)
    review_note: Mapped[str] = mapped_column(String(300), default="", nullable=False)
    submitted_at: Mapped[datetime | None] = mapped_column(DateTime(timezone=True), nullable=True)
    reviewed_at: Mapped[datetime | None] = mapped_column(DateTime(timezone=True), nullable=True)
    reviewed_by: Mapped[str | None] = mapped_column(
        ForeignKey("users.id", ondelete="SET NULL"), nullable=True
    )


class BotAppReview(Base, IdMixin, CreatedAtMixin):
    """应用每次送审的审核记录；保留历史供开发者查看。"""

    __tablename__ = "bot_app_reviews"

    app_id: Mapped[str] = mapped_column(
        ForeignKey("bot_applications.id", ondelete="CASCADE"), index=True
    )
    reviewer_id: Mapped[str | None] = mapped_column(
        ForeignKey("users.id", ondelete="SET NULL"), nullable=True
    )
    decision: Mapped[str] = mapped_column(String(16), nullable=False)
    note: Mapped[str] = mapped_column(String(300), default="", nullable=False)


class BotAppRating(Base, IdMixin, CreatedAtMixin):
    """应用评分：每个用户对每个应用一条，可更新。"""

    __tablename__ = "bot_app_ratings"

    app_id: Mapped[str] = mapped_column(
        ForeignKey("bot_applications.id", ondelete="CASCADE"), index=True
    )
    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    rating: Mapped[int] = mapped_column(Integer, nullable=False)
    comment: Mapped[str] = mapped_column(String(300), default="", nullable=False)
    updated_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, onupdate=utcnow, nullable=False
    )

    __table_args__ = (Index("uq_bot_app_ratings_app_user", "app_id", "user_id", unique=True),)


class BotToken(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "bot_tokens"

    app_id: Mapped[str | None] = mapped_column(
        ForeignKey("bot_applications.id", ondelete="SET NULL"), nullable=True, index=True
    )
    bot_user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), index=True)
    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), index=True)
    token_hash: Mapped[str] = mapped_column(String(128), nullable=False, unique=True)
    # 安装时实际授予的权限（应用声明权限的子集）
    permissions: Mapped[list[str] | None] = mapped_column(JSON, nullable=True)
    revoked: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)


class Webhook(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "webhooks"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), index=True)
    channel_id: Mapped[str] = mapped_column(ForeignKey("channels.id", ondelete="CASCADE"), index=True)
    bot_user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"))
    name: Mapped[str] = mapped_column(String(80), nullable=False)
    # URL token（Discord 风格 /webhooks/{id}/{token}）的哈希
    token_hash: Mapped[str] = mapped_column(String(128), nullable=False, index=True)
    revoked: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)


class SlashCommand(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "slash_commands"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), index=True)
    name: Mapped[str] = mapped_column(String(32), nullable=False)
    description: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    # builtin（内置处理器）/ custom（静态模板）
    kind: Mapped[str] = mapped_column(String(16), default="custom", nullable=False)
    response: Mapped[str] = mapped_column(String(500), default="", nullable=False)
    created_by: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    use_count: Mapped[int] = mapped_column(Integer, default=0, nullable=False)
    last_used_at: Mapped[datetime | None] = mapped_column(DateTime(timezone=True), nullable=True)
    updated_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, onupdate=utcnow, nullable=False
    )

    __table_args__ = (Index("uq_slash_commands_server_name", "server_id", "name", unique=True),)


class CommandUsage(Base, IdMixin, CreatedAtMixin):
    """每次成功执行斜杠命令的明细，用于按用户/频道统计。"""

    __tablename__ = "command_usages"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), index=True)
    # 纯内置 help/shrug 没有 slash_commands 行，command_id 为空。
    command_id: Mapped[str | None] = mapped_column(
        ForeignKey("slash_commands.id", ondelete="CASCADE"), nullable=True, index=True
    )
    command_name: Mapped[str] = mapped_column(String(32), nullable=False, index=True)
    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), index=True)
    channel_id: Mapped[str] = mapped_column(
        ForeignKey("channels.id", ondelete="CASCADE"), index=True
    )

    __table_args__ = (Index("ix_command_usages_server_name", "server_id", "command_name"),)


class ServerEmoji(Base, IdMixin, CreatedAtMixin):
    """服务器自定义表情：图片存对象存储，消息用 `:name:` 引用。"""

    __tablename__ = "server_emojis"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), index=True)
    name: Mapped[str] = mapped_column(String(32), nullable=False)
    uploader_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"))
    storage_key: Mapped[str] = mapped_column(String(255), nullable=False)
    mime: Mapped[str] = mapped_column(String(120), default="image/png", nullable=False)
    size: Mapped[int] = mapped_column(BigInteger, default=0, nullable=False)

    __table_args__ = (Index("uq_server_emojis_server_name", "server_id", "name", unique=True),)


__all__ = [
    "BotAppRating",
    "BotAppReview",
    "BotApplication",
    "BotToken",
    "CommandUsage",
    "ServerEmoji",
    "SlashCommand",
    "Webhook",
]


class EventSubscription(Base, IdMixin, CreatedAtMixin):
    """服务器事件推送订阅；按 GatewayEvent 游标顺序投递。"""

    __tablename__ = "event_subscriptions"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    url: Mapped[str] = mapped_column(String(500), nullable=False)
    secret: Mapped[str] = mapped_column(String(128), nullable=False)
    events: Mapped[list[str] | None] = mapped_column(JSON, nullable=True)
    active: Mapped[bool] = mapped_column(Boolean, default=True, nullable=False)
    created_by: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    last_event_id: Mapped[str | None] = mapped_column(String(24), nullable=True)
    last_status: Mapped[int | None] = mapped_column(Integer, nullable=True)
    last_error: Mapped[str] = mapped_column(Text, default="", nullable=False)
    last_delivery_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )

    __table_args__ = (
        Index("ix_event_subscriptions_server_active", "server_id", "active"),
    )

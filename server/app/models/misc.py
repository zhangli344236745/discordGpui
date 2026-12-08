from datetime import datetime

from sqlalchemy import JSON, Boolean, DateTime, ForeignKey, Index, Integer, String, Text
from sqlalchemy.orm import Mapped, mapped_column

from app.db import utcnow
from app.models.base import Base, CreatedAtMixin, IdMixin


class Notification(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "notifications"

    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), index=True)
    kind: Mapped[str] = mapped_column(String(24), nullable=False)  # mention/unread/dm/friend_request
    target_kind: Mapped[str] = mapped_column(String(16), default="channel", nullable=False)
    target_id: Mapped[str] = mapped_column(String(64), default="", nullable=False)
    title: Mapped[str] = mapped_column(String(190), default="", nullable=False)
    body: Mapped[str] = mapped_column(Text, default="", nullable=False)
    read: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)

    __table_args__ = (Index("ix_notifications_user_read", "user_id", "read", "id"),)


class ErrorEvent(Base, IdMixin):
    """未处理错误聚合：同一指纹累加次数，供运维查询与告警。"""

    __tablename__ = "error_events"

    fingerprint: Mapped[str] = mapped_column(String(32), unique=True, index=True)
    kind: Mapped[str] = mapped_column(String(32), default="unhandled", nullable=False)
    message: Mapped[str] = mapped_column(Text, default="", nullable=False)
    path: Mapped[str] = mapped_column(String(255), default="", nullable=False)
    method: Mapped[str] = mapped_column(String(16), default="", nullable=False)
    status: Mapped[int] = mapped_column(Integer, default=500, nullable=False)
    request_id: Mapped[str] = mapped_column(String(64), default="", nullable=False)
    trace_id: Mapped[str] = mapped_column(String(64), default="", nullable=False)
    count: Mapped[int] = mapped_column(Integer, default=1, nullable=False)
    first_seen: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, nullable=False
    )
    last_seen: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, nullable=False
    )


class StageInstance(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "stage_instances"

    channel_id: Mapped[str] = mapped_column(
        ForeignKey("channels.id", ondelete="CASCADE"), index=True
    )
    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    topic: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    state: Mapped[str] = mapped_column(String(16), default="live", nullable=False)
    started_by: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    ended_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )


class StageMember(Base):
    __tablename__ = "stage_members"

    stage_id: Mapped[str] = mapped_column(
        ForeignKey("stage_instances.id", ondelete="CASCADE"), primary_key=True
    )
    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), primary_key=True
    )
    role: Mapped[str] = mapped_column(String(16), default="audience", nullable=False)
    joined_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, nullable=False
    )


class SupportTicket(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "support_tickets"

    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    category: Mapped[str] = mapped_column(String(16), nullable=False)
    subject: Mapped[str] = mapped_column(String(120), nullable=False)
    body: Mapped[str] = mapped_column(Text, nullable=False)
    status: Mapped[str] = mapped_column(String(16), default="open", nullable=False)
    updated_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, onupdate=utcnow, nullable=False
    )


class SoundboardSound(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "soundboard_sounds"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    name: Mapped[str] = mapped_column(String(32), nullable=False)
    attachment_id: Mapped[str] = mapped_column(
        ForeignKey("attachments.id", ondelete="CASCADE"), nullable=False
    )
    uploader_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), nullable=False
    )

    __table_args__ = (
        Index("ux_soundboard_server_name", "server_id", "name", unique=True),
    )


class MessageReminder(Base, IdMixin, CreatedAtMixin):
    """用户对某条消息设置的提醒；到点由后台扫描投递通知。"""

    __tablename__ = "message_reminders"

    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    kind: Mapped[str] = mapped_column(String(8), nullable=False)  # channel/dm/group
    message_id: Mapped[str] = mapped_column(String(24), nullable=False)
    scope_id: Mapped[str] = mapped_column(String(24), nullable=False)
    title: Mapped[str] = mapped_column(String(190), default="", nullable=False)
    body: Mapped[str] = mapped_column(Text, default="", nullable=False)
    remind_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), nullable=False, index=True
    )
    sent_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    canceled_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )

    __table_args__ = (
        Index("ix_message_reminders_user_at", "user_id", "remind_at"),
    )


class MessageRequest(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "message_requests"

    from_user: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), index=True)
    to_user: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), index=True)
    state: Mapped[str] = mapped_column(String(16), default="pending", nullable=False)
    first_message: Mapped[str] = mapped_column(Text, default="", nullable=False)


class CallSession(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "call_sessions"

    dm_id: Mapped[str] = mapped_column(ForeignKey("dm_channels.id", ondelete="CASCADE"), index=True)
    kind: Mapped[str] = mapped_column(String(8), default="voice", nullable=False)  # voice/video
    # ringing / active / declined / ended
    state: Mapped[str] = mapped_column(String(16), default="ringing", nullable=False)
    caller_id: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    callee_id: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    # accepted / declined / timeout / hangup，用于区分结束原因
    outcome: Mapped[str] = mapped_column(String(16), default="", nullable=False)
    ended_at: Mapped[datetime | None] = mapped_column(DateTime(timezone=True), nullable=True)


class Draft(Base):
    """会话草稿：scope = channel:{id} / dm:{id}。"""

    __tablename__ = "drafts"

    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), primary_key=True)
    scope: Mapped[str] = mapped_column(String(48), primary_key=True)
    content: Mapped[str] = mapped_column(Text, default="", nullable=False)
    attachments: Mapped[list | None] = mapped_column(JSON, nullable=True)
    updated_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, onupdate=utcnow, nullable=False
    )


class LinkPreview(Base, IdMixin, CreatedAtMixin):
    """链接预览缓存：同一 URL 只抓取一次，失败也短期缓存避免重试风暴。"""

    __tablename__ = "link_previews"

    url: Mapped[str] = mapped_column(String(512), nullable=False, unique=True, index=True)
    title: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    description: Mapped[str] = mapped_column(Text, default="", nullable=False)
    image: Mapped[str] = mapped_column(String(512), default="", nullable=False)
    site_name: Mapped[str] = mapped_column(String(80), default="", nullable=False)
    color: Mapped[int] = mapped_column(Integer, default=0x5865F2, nullable=False)
    ok: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)
    fetched_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, nullable=False
    )

    def payload(self) -> dict:
        return {
            "url": self.url,
            "title": self.title,
            "description": self.description,
            "image": self.image,
            "site_name": self.site_name,
            "color": self.color,
        }


class ScheduledMessage(Base, IdMixin, CreatedAtMixin):
    """未来发送的文本消息；由后台任务扫描 pending 项投递。"""

    __tablename__ = "scheduled_messages"

    author_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    scope_type: Mapped[str] = mapped_column(String(16), nullable=False)
    scope_id: Mapped[str] = mapped_column(String(24), nullable=False)
    content: Mapped[str] = mapped_column(Text, nullable=False)
    attachment_ids: Mapped[list[str] | None] = mapped_column(JSON, nullable=True)
    send_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), nullable=False)
    status: Mapped[str] = mapped_column(String(16), default="pending", nullable=False)
    error: Mapped[str] = mapped_column(Text, default="", nullable=False)
    sent_message_id: Mapped[str | None] = mapped_column(String(24), nullable=True)

    __table_args__ = (
        Index("ix_scheduled_messages_status_at", "status", "send_at"),
        Index("ix_scheduled_messages_scope", "scope_type", "scope_id", "author_id"),
    )


class Appeal(Base, IdMixin, CreatedAtMixin):
    """被封禁成员提交的申诉；管理员可通过后自动解封。"""

    __tablename__ = "ban_appeals"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    reason: Mapped[str] = mapped_column(Text, nullable=False)
    status: Mapped[str] = mapped_column(String(16), default="pending", nullable=False)
    reviewed_by: Mapped[str | None] = mapped_column(String(24), nullable=True)
    review_note: Mapped[str] = mapped_column(Text, default="", nullable=False)
    reviewed_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )

    __table_args__ = (
        Index("ix_ban_appeals_server_status", "server_id", "status", "created_at"),
    )


class ServiceCheck(Base, IdMixin, CreatedAtMixin):
    """健康检查采样点，用于计算 SLA / 可用率。"""

    __tablename__ = "service_checks"

    component: Mapped[str] = mapped_column(String(24), nullable=False, index=True)
    status: Mapped[str] = mapped_column(String(16), nullable=False)
    checked_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), nullable=False, index=True
    )


class ServiceIncident(Base, IdMixin, CreatedAtMixin):
    """SLA 降级事件：从降级开始到恢复。"""

    __tablename__ = "service_incidents"

    started_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), nullable=False)
    ended_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    detail: Mapped[str] = mapped_column(Text, default="", nullable=False)

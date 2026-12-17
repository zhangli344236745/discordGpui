from datetime import datetime

from sqlalchemy import (
    JSON,
    Boolean,
    DateTime,
    ForeignKey,
    Index,
    Integer,
    String,
    Text,
    UniqueConstraint,
)
from sqlalchemy.orm import Mapped, mapped_column

from app.db import utcnow
from app.models.base import Base, CreatedAtMixin, IdMixin


class Server(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "servers"

    name: Mapped[str] = mapped_column(String(100), nullable=False)
    icon_color: Mapped[int] = mapped_column(Integer, default=0x5865F2, nullable=False)
    icon_url: Mapped[str] = mapped_column(String(500), default="", nullable=False)
    banner_url: Mapped[str] = mapped_column(String(500), default="", nullable=False)
    description: Mapped[str] = mapped_column(Text, default="", nullable=False)
    owner_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), index=True)
    is_public: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)
    category: Mapped[str] = mapped_column(String(32), default="other", nullable=False)
    tags: Mapped[list] = mapped_column(JSON, default=list, nullable=False)
    # 0 无 / 1 需验证邮箱 / 2 验证邮箱 + 账号满 5 分钟 / 3 + 满 10 分钟
    verification_level: Mapped[int] = mapped_column(Integer, default=0, nullable=False)
    join_approval: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)
    join_question: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    join_questions: Mapped[list] = mapped_column(JSON, default=list, nullable=False)
    template_key: Mapped[str | None] = mapped_column(String(32), nullable=True)
    member_count: Mapped[int] = mapped_column(Integer, default=0, nullable=False)
    notify_level: Mapped[str] = mapped_column(String(16), default="all", nullable=False)
    position: Mapped[int] = mapped_column(Integer, default=0, nullable=False)
    # 发现页审核：draft/pending/approved/rejected
    discovery_status: Mapped[str] = mapped_column(
        String(16), default="draft", nullable=False
    )
    discovery_note: Mapped[str] = mapped_column(String(300), default="", nullable=False)
    discovery_submitted_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    discovery_reviewed_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    discovery_reviewed_by: Mapped[str | None] = mapped_column(String(24), nullable=True)
    # 发现页试读频道：非成员可只读最近消息
    preview_channel_id: Mapped[str | None] = mapped_column(String(24), nullable=True)
    # 值班联系人：举报等审核事件优先通知
    oncall_user_id: Mapped[str | None] = mapped_column(String(24), nullable=True)
    oncall_note: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    # 只读 iCal 订阅令牌哈希；明文只在生成时返回一次
    oncall_feed_token_hash: Mapped[str | None] = mapped_column(
        String(128), nullable=True
    )
    # 服务器活动只读 iCal 订阅令牌哈希
    event_feed_token_hash: Mapped[str | None] = mapped_column(
        String(128), nullable=True
    )
    event_feed_created_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    # 新成员加入时是否通知服务器所有者
    join_notify: Mapped[bool] = mapped_column(Boolean, default=True, nullable=False)
    # 新成员自动分配的角色 ID 列表
    join_role_ids: Mapped[list] = mapped_column(JSON, default=list, nullable=False)
    # 成员可自行领取的角色 ID 列表
    self_role_ids: Mapped[list] = mapped_column(JSON, default=list, nullable=False)
    # 新成员欢迎消息落地的文字频道；None 表示关闭
    welcome_channel_id: Mapped[str | None] = mapped_column(String(24), nullable=True)
    welcome_message_template: Mapped[str] = mapped_column(
        String(200), default="", nullable=False
    )
    updated_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, onupdate=utcnow, nullable=False
    )


class MemberNote(Base, IdMixin, CreatedAtMixin):
    """成员审核备注：仅具备 KICK_MEMBERS 的管理者可见，记录上下文。"""

    __tablename__ = "member_notes"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    target_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    author_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"))
    content: Mapped[str] = mapped_column(String(500), nullable=False)
    archived: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)


class ServerTemplate(Base, IdMixin, CreatedAtMixin):
    """可分享的服务器结构模板：仅保存分类/频道，不含成员与消息。"""

    __tablename__ = "server_templates"

    code: Mapped[str] = mapped_column(String(16), unique=True, index=True)
    name: Mapped[str] = mapped_column(String(100), default="", nullable=False)
    description: Mapped[str] = mapped_column(String(500), default="", nullable=False)
    creator_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"))
    source_server_id: Mapped[str | None] = mapped_column(
        ForeignKey("servers.id", ondelete="SET NULL"), nullable=True
    )
    structure: Mapped[dict] = mapped_column(JSON, default=dict, nullable=False)
    usage_count: Mapped[int] = mapped_column(Integer, default=0, nullable=False)
    taken_down: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)


class TemplateUse(Base, IdMixin, CreatedAtMixin):
    """模板使用记录：按模板记录创建/应用的时间与服务器。"""

    __tablename__ = "template_uses"

    template_id: Mapped[str] = mapped_column(
        ForeignKey("server_templates.id", ondelete="CASCADE"), index=True
    )
    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"))
    server_id: Mapped[str | None] = mapped_column(
        ForeignKey("servers.id", ondelete="SET NULL"), nullable=True
    )
    kind: Mapped[str] = mapped_column(String(16), default="create", nullable=False)


class TemplateReport(Base, IdMixin, CreatedAtMixin):
    """模板举报：去重后由平台管理员处理。"""

    __tablename__ = "template_reports"

    template_id: Mapped[str] = mapped_column(
        ForeignKey("server_templates.id", ondelete="CASCADE"), index=True
    )
    reporter_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"))
    reason: Mapped[str] = mapped_column(String(64), default="", nullable=False)
    detail: Mapped[str] = mapped_column(String(500), default="", nullable=False)
    status: Mapped[str] = mapped_column(String(16), default="pending", nullable=False)

    __table_args__ = (
        Index("uq_template_reports_reporter", "reporter_id", "template_id", unique=True),
    )


class JoinRequest(Base, IdMixin, CreatedAtMixin):
    """发现页加入申请：服务器开启 join_approval 后需管理员审批。"""

    __tablename__ = "join_requests"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    status: Mapped[str] = mapped_column(String(16), default="pending", nullable=False)
    invite_code: Mapped[str | None] = mapped_column(String(24), nullable=True)
    reject_reason: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    question: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    answer: Mapped[str] = mapped_column(String(500), default="", nullable=False)
    questions: Mapped[list] = mapped_column(JSON, default=list, nullable=False)
    answers: Mapped[list] = mapped_column(JSON, default=list, nullable=False)
    decided_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )

    __table_args__ = (
        Index("uq_join_requests_server_user", "server_id", "user_id", unique=True),
    )


class ServerMember(Base):
    __tablename__ = "server_members"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), primary_key=True)
    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), primary_key=True)
    nickname: Mapped[str] = mapped_column(String(32), default="", nullable=False)
    joined_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), default=utcnow, nullable=False)
    timeout_until: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    timeout_reason: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    timeout_by: Mapped[str | None] = mapped_column(String(24), nullable=True)

    __table_args__ = (Index("ix_server_members_user", "user_id"),)


class Role(Base, IdMixin, CreatedAtMixin):
    __tablename__ = "roles"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), index=True)
    name: Mapped[str] = mapped_column(String(32), nullable=False)
    color: Mapped[int] = mapped_column(Integer, default=0x99AAB5, nullable=False)
    icon: Mapped[str] = mapped_column(String(32), default="", nullable=False)
    position: Mapped[int] = mapped_column(Integer, default=0, nullable=False)
    is_everyone: Mapped[bool] = mapped_column(Boolean, default=False, nullable=False)


class MemberEvent(Base, IdMixin):
    """成员加入/离开事件，用于增长统计。"""

    __tablename__ = "member_events"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    kind: Mapped[str] = mapped_column(String(8), nullable=False)
    source: Mapped[str] = mapped_column(String(16), default="", nullable=False)
    created_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, nullable=False
    )

    __table_args__ = (Index("ix_member_events_server_created", "server_id", "created_at"),)


class MemberRole(Base):
    __tablename__ = "member_roles"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), primary_key=True)
    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), primary_key=True)
    role_id: Mapped[str] = mapped_column(ForeignKey("roles.id", ondelete="CASCADE"), primary_key=True)


class PermissionGrant(Base):
    """角色 × 权限位的三态：inherit / allow / deny。只存非 inherit 的行。"""

    __tablename__ = "permission_grants"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), primary_key=True)
    role_id: Mapped[str] = mapped_column(ForeignKey("roles.id", ondelete="CASCADE"), primary_key=True)
    permission: Mapped[str] = mapped_column(String(32), primary_key=True)
    state: Mapped[str] = mapped_column(String(8), nullable=False)


class ChannelOverride(Base):
    __tablename__ = "channel_overrides"

    channel_id: Mapped[str] = mapped_column(ForeignKey("channels.id", ondelete="CASCADE"), primary_key=True)
    role_id: Mapped[str] = mapped_column(ForeignKey("roles.id", ondelete="CASCADE"), primary_key=True)
    permission: Mapped[str] = mapped_column(String(32), primary_key=True)
    state: Mapped[str] = mapped_column(String(8), nullable=False)


class Ban(Base, CreatedAtMixin):
    __tablename__ = "bans"

    server_id: Mapped[str] = mapped_column(ForeignKey("servers.id", ondelete="CASCADE"), primary_key=True)
    user_id: Mapped[str] = mapped_column(ForeignKey("users.id", ondelete="CASCADE"), primary_key=True)
    reason: Mapped[str] = mapped_column(String(190), default="", nullable=False)
    banned_by: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)

    __table_args__ = (UniqueConstraint("server_id", "user_id", name="ux_bans_server_user"),)


class ServerOncallShift(Base, IdMixin, CreatedAtMixin):
    """值班轮班：按时间区间指定负责人，优先于服务器兜底值班人。"""

    __tablename__ = "server_oncall_shifts"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    user_id: Mapped[str] = mapped_column(
        ForeignKey("users.id", ondelete="CASCADE"), index=True
    )
    starts_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), nullable=False)
    ends_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), nullable=False)
    note: Mapped[str] = mapped_column(String(200), default="", nullable=False)
    created_by: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    start_notified_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )
    end_notified_at: Mapped[datetime | None] = mapped_column(
        DateTime(timezone=True), nullable=True
    )

    __table_args__ = (
        Index("ix_server_oncall_shifts_server_time", "server_id", "starts_at", "ends_at"),
    )


class PermissionChange(Base, IdMixin, CreatedAtMixin):
    """权限矩阵/频道覆盖的结构化差异，用于审计报告。"""

    __tablename__ = "permission_changes"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    actor_id: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)
    scope: Mapped[str] = mapped_column(String(8), nullable=False)  # server/channel
    channel_id: Mapped[str | None] = mapped_column(
        ForeignKey("channels.id", ondelete="SET NULL"), nullable=True
    )
    changes: Mapped[list] = mapped_column(JSON, default=list, nullable=False)


class PermissionTemplate(Base, IdMixin, CreatedAtMixin):
    """服务器权限模板快照，支持多版本保存与复用。"""

    __tablename__ = "permission_templates"

    server_id: Mapped[str] = mapped_column(
        ForeignKey("servers.id", ondelete="CASCADE"), index=True
    )
    name: Mapped[str] = mapped_column(String(64), nullable=False)
    version: Mapped[int] = mapped_column(Integer, nullable=False)
    template: Mapped[dict] = mapped_column(JSON, nullable=False)
    created_by: Mapped[str] = mapped_column(ForeignKey("users.id"), nullable=False)

    __table_args__ = (
        Index(
            "uq_permission_templates_server_name_version",
            "server_id",
            "name",
            "version",
            unique=True,
        ),
    )

from pydantic import BaseModel, ConfigDict, Field


class ServerOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)

    id: str
    name: str
    icon_color: int
    icon_url: str = ""
    banner_url: str = ""
    description: str
    owner_id: str
    is_public: bool
    category: str
    tags: list[str] = Field(default_factory=list)
    verification_level: int = 0
    join_approval: bool = False
    join_question: str = ""
    join_questions: list[str] = Field(default_factory=list)
    member_count: int
    notify_level: str
    discovery_status: str = "draft"
    discovery_note: str = ""
    preview_channel_id: str | None = None
    join_notify: bool = True
    join_role_ids: list[str] = Field(default_factory=list)
    self_role_ids: list[str] = Field(default_factory=list)
    welcome_channel_id: str | None = None
    welcome_message_template: str = ""


class ServerCreate(BaseModel):
    name: str = Field(default="", max_length=100)
    icon_color: int = Field(default=0x5865F2, ge=0, le=0xFFFFFF)
    template_key: str | None = Field(default=None, max_length=32)
    template_code: str | None = Field(default=None, max_length=16)
    is_public: bool = False


class ServerTemplateCreate(BaseModel):
    name: str = Field(default="", max_length=100)
    description: str = Field(default="", max_length=500)


class JoinRequestReject(BaseModel):
    reason: str = Field(default="", max_length=200)


class JoinApplyIn(BaseModel):
    answer: str = Field(default="", max_length=500)
    answers: list[str] | None = Field(default=None, max_length=3)


class JoinRequestBatchIn(BaseModel):
    action: str = Field(pattern="^(approve|reject)$")
    request_ids: list[str] = Field(min_length=1, max_length=50)
    reason: str = Field(default="", max_length=200)


class ServerTemplateApplyIn(BaseModel):
    template_id: str = Field(min_length=1, max_length=24)


class TemplateReportIn(BaseModel):
    reason: str = Field(default="", max_length=64)
    detail: str = Field(default="", max_length=500)


class TemplateReportResolve(BaseModel):
    action: str = Field(pattern="^(takedown|reject)$")
    note: str = Field(default="", max_length=300)


class TemplateVisibilityIn(BaseModel):
    taken_down: bool


class ServerTemplateOut(BaseModel):
    id: str
    code: str
    name: str
    description: str
    usage_count: int
    categories: int
    channels: int
    created_at: str
    taken_down: bool = False
    preview: list[dict] | None = None


class ServerIconIn(BaseModel):
    attachment_id: str = Field(min_length=1, max_length=32)


class ServerPatch(BaseModel):
    name: str | None = Field(default=None, min_length=1, max_length=100)
    description: str | None = Field(default=None, max_length=2000)
    icon_color: int | None = Field(default=None, ge=0, le=0xFFFFFF)
    is_public: bool | None = None
    category: str | None = Field(default=None, max_length=32)
    tags: list[str] | None = Field(default=None, max_length=5)
    verification_level: int | None = Field(default=None, ge=0, le=3)
    join_approval: bool | None = None
    join_question: str | None = Field(default=None, max_length=200)
    join_questions: list[str] | None = Field(default=None, max_length=3)
    notify_level: str | None = Field(default=None, pattern="^(all|mentions|none)$")
    join_notify: bool | None = None
    join_role_ids: list[str] | None = Field(default=None, max_length=10)
    self_role_ids: list[str] | None = Field(default=None, max_length=10)
    welcome_channel_id: str | None = None
    welcome_message_template: str | None = Field(default=None, max_length=200)


class SelfRoleToggle(BaseModel):
    assigned: bool = True


class MemberOut(BaseModel):
    user_id: str
    name: str
    color: int
    nickname: str
    roles: list[str]
    status: str
    joined_at: str


class MemberPatch(BaseModel):
    nickname: str | None = Field(default=None, max_length=32)


class RoleOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)

    id: str
    server_id: str
    name: str
    color: int
    position: int
    is_everyone: bool


class RoleCreate(BaseModel):
    name: str = Field(min_length=1, max_length=32)
    color: int = Field(default=0x99AAB5, ge=0, le=0xFFFFFF)
    position: int = 0


class RolePatch(BaseModel):
    name: str | None = Field(default=None, min_length=1, max_length=32)
    color: int | None = Field(default=None, ge=0, le=0xFFFFFF)
    position: int | None = None


class PermissionItem(BaseModel):
    role_id: str
    permission: str
    state: str = Field(pattern="^(inherit|allow|deny)$")


class PermissionBulk(BaseModel):
    items: list[PermissionItem]


class BanCreate(BaseModel):
    user_id: str
    reason: str = Field(default="", max_length=190)
    delete_days: int = Field(default=0, ge=0, le=7)


class BanOut(BaseModel):
    user_id: str
    name: str
    reason: str
    banned_by: str
    created_at: str


class InviteCreate(BaseModel):
    channel_id: str
    max_uses: int | None = Field(default=None, ge=0, le=100)
    expires_in_minutes: int | None = Field(default=None, ge=0, le=60 * 24 * 30)


class InviteOut(BaseModel):
    code: str
    server_id: str
    channel_id: str
    uses: int
    max_uses: int | None
    expires_at: str | None
    revoked: bool
    valid: bool


class DiscoverReviewIn(BaseModel):
    decision: str = Field(pattern="^(approve|reject)$")
    note: str = Field(default="", max_length=300)


class DiscoverPreviewChannelIn(BaseModel):
    channel_id: str | None = Field(default=None, max_length=24)

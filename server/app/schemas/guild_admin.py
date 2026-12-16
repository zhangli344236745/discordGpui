from pydantic import BaseModel, Field

PERMISSION_STATE = "^(allow|deny|inherit)$"


class MemberOut(BaseModel):
    user_id: str
    username: str
    tag: str
    display_name: str
    nickname: str
    avatar_color: int
    status: str
    role_ids: list[str] = []
    joined_at: str
    joined_rank: int = 0
    joined_minutes: int = 0
    is_owner: bool = False


class MemberNotePruneIn(BaseModel):
    days: int = Field(ge=1, le=3650)


class MemberNoteIn(BaseModel):
    content: str = Field(min_length=1, max_length=500)


class MemberPatch(BaseModel):
    nickname: str = Field(default="", max_length=32)


class MemberTimeoutIn(BaseModel):
    minutes: int | None = Field(default=None, ge=0, le=7 * 24 * 60)
    reason: str = Field(default="", max_length=200)


class RoleCreate(BaseModel):
    name: str = Field(min_length=1, max_length=32)
    color: int = Field(default=0x99AAB5, ge=0, le=0xFFFFFF)
    icon: str | None = Field(default=None, max_length=32)
    position: int | None = Field(default=None, ge=0)


class RolePatch(BaseModel):
    name: str | None = Field(default=None, min_length=1, max_length=32)
    color: int | None = Field(default=None, ge=0, le=0xFFFFFF)
    icon: str | None = Field(default=None, max_length=32)
    position: int | None = Field(default=None, ge=0)


class RoleBulkAssignIn(BaseModel):
    user_ids: list[str] = Field(min_length=1, max_length=100)
    assigned: bool = True


class RoleOrderIn(BaseModel):
    role_ids: list[str] = Field(min_length=1, max_length=250)


class RoleAssignIn(BaseModel):
    assigned: bool = True


class PermissionItem(BaseModel):
    role_id: str
    permission: str
    state: str = Field(pattern=PERMISSION_STATE)


class BatchOverridesIn(BaseModel):
    channel_ids: list[str] = Field(min_length=1, max_length=50)
    items: list[PermissionItem] = Field(min_length=1, max_length=100)


class PermissionMatrixIn(BaseModel):
    items: list[PermissionItem] = Field(default_factory=list)


class BanIn(BaseModel):
    user_id: str
    reason: str = Field(default="", max_length=190)
    delete_days: int = Field(default=0, ge=0, le=7)


class OncallIn(BaseModel):
    user_id: str | None = Field(default=None, max_length=24)
    note: str = Field(default="", max_length=200)


class OncallShiftIn(BaseModel):
    user_id: str = Field(min_length=1, max_length=24)
    starts_at: str = Field(min_length=10, max_length=40)
    ends_at: str = Field(min_length=10, max_length=40)
    note: str = Field(default="", max_length=200)

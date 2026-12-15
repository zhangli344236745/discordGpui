from datetime import datetime

from pydantic import BaseModel, ConfigDict, Field


class UserOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)

    id: str
    username: str
    tag: str
    display_name: str
    avatar_color: int
    about: str
    custom_status: str = ""
    custom_status_expires_at: datetime | None = None
    status: str
    email: str | None = None
    email_verified: bool = False
    totp_enabled: bool = False
    platform_admin: bool = False


class AuthorOut(BaseModel):
    """消息 / 成员里内嵌的轻量作者信息，避免前端再查一次。"""

    id: str
    name: str
    color: int
    bot: bool = False


class TranslationTargetIn(BaseModel):
    target: str | None = Field(default=None, max_length=8)
    hide_original: bool | None = None


class ServerFolderIn(BaseModel):
    name: str = Field(min_length=1, max_length=32)
    color: int | None = Field(default=None, ge=0, le=0xFFFFFF)


class ServerFolderPatch(BaseModel):
    name: str | None = Field(default=None, min_length=1, max_length=32)
    color: int | None = Field(default=None, ge=0, le=0xFFFFFF)
    collapsed: bool | None = None
    server_ids: list[str] | None = Field(default=None, max_length=100)


class ChannelFavoriteOrderIn(BaseModel):
    order: list[str] = Field(default_factory=list, max_length=200)


class ServerFolderOrderIn(BaseModel):
    order: list[str] = Field(default_factory=list, max_length=100)


class UserPatch(BaseModel):
    display_name: str | None = Field(default=None, max_length=32)
    username: str | None = Field(default=None, min_length=2, max_length=32)
    email: str | None = None
    about: str | None = Field(default=None, max_length=190)
    custom_status: str | None = Field(default=None, max_length=128)
    custom_status_duration_minutes: int | None = Field(default=None, ge=0, le=10080)
    avatar_color: int | None = Field(default=None, ge=0, le=0xFFFFFF)


class StatusIn(BaseModel):
    status: str = Field(pattern="^(online|idle|dnd|invisible|offline)$")


class SettingsOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)

    theme: str
    locale: str
    volume: int
    show_timestamps: bool
    show_emoji: bool
    compact_messages: bool
    notify_level: str


class SettingsPatch(BaseModel):
    theme: str | None = Field(default=None, pattern="^(dark|light|system)$")
    locale: str | None = None
    volume: int | None = Field(default=None, ge=0, le=100)
    show_timestamps: bool | None = None
    show_emoji: bool | None = None
    compact_messages: bool | None = None
    notify_level: str | None = Field(default=None, pattern="^(all|mentions|none)$")

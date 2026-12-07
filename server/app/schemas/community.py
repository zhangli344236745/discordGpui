from pydantic import BaseModel, Field


class InviteCreate(BaseModel):
    expiry: str = Field(default="7d", pattern="^(1h|1d|7d|never)$")
    max_uses: int | None = Field(default=None, ge=1, le=1000)


class AutoModRuleIn(BaseModel):
    name: str = Field(min_length=1, max_length=64)
    action: str = Field(default="block", pattern="^(block|warn)$")
    keywords: list[str] = Field(default_factory=list, max_length=50)
    enabled: bool = True
    trigger: str = Field(default="keyword", pattern="^(keyword|link|mention_spam|rate)$")
    allow_domains: list[str] = Field(default_factory=list, max_length=50)
    max_links: int = Field(default=0, ge=0, le=50)
    mention_limit: int = Field(default=5, ge=1, le=50)
    rate_limit: int = Field(default=10, ge=1, le=100)
    rate_window_seconds: int = Field(default=10, ge=1, le=3600)
    exempt_role_ids: list[str] = Field(default_factory=list, max_length=20)
    exempt_channel_ids: list[str] = Field(default_factory=list, max_length=20)
    exempt_category_ids: list[str] = Field(default_factory=list, max_length=20)
    active_from: str = Field(default="", max_length=40)
    active_until: str = Field(default="", max_length=40)
    daily_from: str = Field(default="", pattern=r"^$|^([01]\d|2[0-3]):[0-5]\d$")
    daily_until: str = Field(default="", pattern=r"^$|^([01]\d|2[0-3]):[0-5]\d$")
    daily_days: list[int] = Field(default_factory=list, max_length=7)
    holiday_mode: str = Field(default="normal", pattern="^(normal|active|inactive)$")


class AutoModRulePatch(BaseModel):
    name: str | None = Field(default=None, min_length=1, max_length=64)
    action: str | None = Field(default=None, pattern="^(block|warn)$")
    keywords: list[str] | None = Field(default=None, max_length=50)
    enabled: bool | None = None
    trigger: str | None = Field(default=None, pattern="^(keyword|link|mention_spam|rate)$")
    allow_domains: list[str] | None = Field(default=None, max_length=50)
    max_links: int | None = Field(default=None, ge=0, le=50)
    mention_limit: int | None = Field(default=None, ge=1, le=50)
    rate_limit: int | None = Field(default=None, ge=1, le=100)
    rate_window_seconds: int | None = Field(default=None, ge=1, le=3600)
    exempt_role_ids: list[str] | None = Field(default=None, max_length=20)
    exempt_channel_ids: list[str] | None = Field(default=None, max_length=20)
    exempt_category_ids: list[str] | None = Field(default=None, max_length=20)
    active_from: str | None = Field(default=None, max_length=40)
    active_until: str | None = Field(default=None, max_length=40)
    daily_from: str | None = Field(default=None, pattern=r"^$|^([01]\d|2[0-3]):[0-5]\d$")
    daily_until: str | None = Field(default=None, pattern=r"^$|^([01]\d|2[0-3]):[0-5]\d$")
    daily_days: list[int] | None = Field(default=None, max_length=7)
    holiday_mode: str | None = Field(default=None, pattern="^(normal|active|inactive)$")


class AutoModTestIn(BaseModel):
    content: str = Field(min_length=1, max_length=4000)


class AutoModImportIn(BaseModel):
    rules: list[AutoModRuleIn] = Field(min_length=1, max_length=50)


class AutoModHolidayIn(BaseModel):
    date: str = Field(pattern=r"^\d{4}-\d{2}-\d{2}$")
    name: str = Field(default="", max_length=64)

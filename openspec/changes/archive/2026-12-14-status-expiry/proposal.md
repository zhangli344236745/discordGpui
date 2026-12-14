# Proposal

## Why

自定义状态只能手动清除，忘记更新时会长期显示过期信息；Discord 的「清除时间」是常用能力。

## What Changes

- `users` 新增 `custom_status_expires_at`。
- `PATCH /users/@me` 支持 `custom_status_duration_minutes`（0=永久，1–10080 分钟）。
- 状态文本过期后读取即屏蔽，后台扫描器落库清除。
- 清除后向本人推 `CUSTOM_STATUS_CLEARED`，向好友推空 `PRESENCE_UPDATE`。
- 账户设置新增 30 分钟 / 1 小时 / 4 小时 / 24 小时 / 7 天 / 永不色板，并提示当前已设置自动清除。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-identity`：自定义状态过期。
- `client-platform`：状态清除时长选择与到期同步。

## Impact

- **服务端**：`models/user.py`、`schemas/user.py`、`api/v1/users.py`、`services/status_expiry.py`、`services/social.py`、`guild_admin.py`、`dm.py`、`main.py`、`realtime/events.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`data/models.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

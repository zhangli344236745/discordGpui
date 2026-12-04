# Proposal

## Why

角色豁免只能覆盖成员维度，管理员仍可能需要让公告、日志或机器人频道完全不参与自动审核，避免误伤系统消息。

## What Changes

- 自动审核规则新增 `exempt_channel_ids` 频道豁免列表。
- 规则命中的频道在豁免列表内时跳过该规则，其他规则仍生效。
- 创建/更新时校验频道属于当前服务器，最多 20 个。
- 客户端自动审核页新增豁免频道 chips。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：自动审核频道豁免。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、`api/v1/messages.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

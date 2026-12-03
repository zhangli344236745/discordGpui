# Proposal

## Why

频道权限向导目前一次只能改一个频道。多频道活动（如活动分类、只读公告区）需要重复操作，容易漏配。

## What Changes

- 新增 `POST /servers/{id}/overrides/batch`，一次把同一组权限覆盖应用到最多 50 个频道。
- 每个目标频道分别校验 `MANAGE_CHANNELS` 与角色层级。
- 频道权限弹层新增「批量应用」：选择其他频道后应用当前角色的六项设置。
- 批量成功后关闭选择、清空已选并刷新当前频道覆盖。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：频道权限批量应用。

## Impact

- **服务端**：`schemas/guild_admin.py`、`api/v1/members.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/chat/channel_permissions.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

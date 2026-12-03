# Proposal

## Why

角色详情只能逐个成员点击加入/移除。为大量成员配置同一角色时需要重复点击，效率低且容易漏人。

## What Changes

- 新增 `PUT /servers/{id}/roles/{role_id}/members`，批量授予或移除一个角色。
- 角色详情成员区新增「全部加入」「全部移除」。
- 批量操作仍校验 `MANAGE_ROLES`、角色层级与成员归属。
- 广播成员更新并写审计。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：角色成员批量授予/移除。

## Impact

- **服务端**：`schemas/guild_admin.py`、`api/v1/members.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

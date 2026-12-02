# Proposal

## Why

服务端早已支持频道级权限覆盖，但客户端没有入口。管理员只能调整服务器级角色权限，无法为单个频道做「只读」「禁止发言」等精细控制，这是服务器权限能力的主要缺口。

## What Changes

- 频道操作菜单新增「频道权限」入口。
- 新增频道权限弹层：选择角色后，对常用频道权限设置「继承 / 允许 / 拒绝」。
- 支持保存与一键重置选中角色的频道覆盖。
- 复用现有 `GET/PUT /channels/{id}/overrides`，不新增后端契约。
- 变更通过 `PERMISSIONS_UPDATE` 实时同步；无权用户由服务端拒绝。

**BREAKING**：无。仅客户端入口与界面。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：频道权限向导。

## Impact

- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/channel_menu.rs`、`ui/chat/channel_permissions.rs`、`ui/chat/mod.rs`。
- **验证**：pytest（覆盖既有覆盖接口）、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

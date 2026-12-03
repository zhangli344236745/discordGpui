# Proposal

## Why

服务器级角色权限矩阵有 13 项三态设置，管理员新建角色后要逐项配置。常见角色（只读、成员、版主、管理员）可以一键套用，减少重复操作。

## What Changes

- 权限页顶部新增「快速模板」：只读、成员、版主、管理员。
- 模板只修改当前角色的 13 项本地状态，随后复用现有 `PUT /servers/{id}/permissions` 批量保存。
- 保留逐项微调能力。

**BREAKING**：无。仅客户端交互。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：服务器角色权限预设。

## Impact

- **客户端**：`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

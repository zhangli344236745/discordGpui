# Proposal

## Why

客户端的 13 项权限键位与后端契约不一致（如 `view_channels` vs `VIEW_CHANNEL`），导致角色权限矩阵读写失配；同时管理员无法查看某成员在某频道的最终权限来源。

## What Changes

- 将客户端权限矩阵键位对齐到服务端 `ALL_PERMISSIONS` 的 13 项。
- 新增 `GET /channels/{id}/members/{user_id}/permissions`，返回成员角色与频道最终权限。
- 成员右键菜单新增「查看频道权限」，展示角色来源和允许/未授予的权限。
- 新增键位契约单测与后端权限检查测试。

**BREAKING**：无。修正客户端内部键位；接口为新增只读端点。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：权限键位对齐与成员权限检查。

## Impact

- **服务端**：`api/v1/members.py`。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/member_menu.rs`、`ui/chat/member_permissions.rs`、`ui/chat/mod.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

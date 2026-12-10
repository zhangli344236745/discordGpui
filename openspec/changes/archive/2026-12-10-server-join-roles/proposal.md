# Proposal

## Why

新成员加入后需要管理员手动分配角色；缺少自动角色会让新人看不到对应频道或权限。

## What Changes

- `servers` 新增 `join_role_ids`（最多 10 个）。
- 通过邀请或发现页加入时，自动分配配置的角色。
- PATCH 校验角色归属与 @everyone 排除。
- 服务器设置概览新增「入群自动角色」多选 Chip。
- 新增迁移、接口与自动分配测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：入群自动角色。
- `client-platform`：自动角色设置。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/invites.py`、`services/member_join.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。

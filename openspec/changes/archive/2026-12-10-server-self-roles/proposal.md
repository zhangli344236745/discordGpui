# Proposal

## Why

成员无法自行领取兴趣或通知类角色，管理员需要手动分配；缺少 Discord 常用的自选角色能力。

## What Changes

- `servers` 新增 `self_role_ids`（最多 10 个）。
- 新增 `GET /servers/{id}/self-roles` 与 `PUT /servers/{id}/self-roles/{role_id}`。
- 成员可在服务器菜单中领取/取消角色；管理员在概览页配置可领取角色。
- 新增迁移、权限与切换测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：成员自我分配角色。
- `client-platform`：自我角色设置与领取入口。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_menu.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

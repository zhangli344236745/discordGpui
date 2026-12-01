# Proposal

## Why

角色已有 `position` 字段与服务端层级校验，但客户端按名称排序展示，管理员无法调整层级。成员分组、权限优先级和“不能操作同级或更高角色”的规则因此难以直观管理。

## What Changes

- 服务端新增角色整体排序接口，一次提交完整角色顺序。
- 服务端按操作者最高角色划分可移动范围：只重排严格低于自己的角色，顶部角色保持固定。
- 客户端角色列表改为按服务端层级顺序展示，不再按名称排序。
- 角色列表每行新增上移/下移按钮，点击后乐观更新并提交新顺序；失败回滚。
- 保持 `@everyone` 恒为最低，删除/改名/换色行为不变。

**BREAKING**：无。新增接口；现有 `PATCH /roles/{id}` 仍可用。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：角色层级排序。

## Impact

- **服务端**：`api/v1/members.py`、`schemas/guild_admin.py`。
- **客户端**：`net/api.rs`、`net/hydrate.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

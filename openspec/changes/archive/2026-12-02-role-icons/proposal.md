# Proposal

## Why

角色目前只有名称与颜色。Discord 支持为角色设置图标，让成员列表、角色设置和权限页更容易辨认。角色层级已经可以排序，缺少图标是服务器管理能力的最后一个明显缺口。

## What Changes

- 角色新增 `icon` 字段，支持 emoji 或短文本（最多 32 字符）。
- 角色创建、修改、列表与实时事件携带图标。
- 客户端角色列表与成员分组标题展示角色图标；无图标时回退到颜色圆点。
- 角色设置详情新增图标输入与保存按钮。
- `@everyone` 同样可以设置图标，但不可删除、位置仍固定最低。

**BREAKING**：无。新增列与可选字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：角色图标。

## Impact

- **服务端**：`models/guild.py`、`api/v1/members.py`、`schemas/guild_admin.py`、Alembic 迁移。
- **客户端**：`net/dto.rs`、`net/api.rs`、`data/models.rs`、`net/hydrate.rs`、`app.rs`、`ui/server_settings/pages.rs`、`ui/member_list.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

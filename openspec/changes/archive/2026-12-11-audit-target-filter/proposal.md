# Proposal

## Why

审计已记录 target，但客户端未展示或利用；管理员无法按角色/成员/频道追溯操作。

## What Changes

- 审计行显示 target 的可读名称（角色/成员/频道），未知时回退 ID。
- 点击 target 按该目标筛选。
- 顶部显示「筛选: 目标 ×」Chip 清除。
- 搜索仍覆盖 target。
- 导出跟随筛选。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：审计目标展示与筛选。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

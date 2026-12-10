# Proposal

## Why

成员页只能按角色筛选，管理员无法快速找出新加入或长期未活跃的成员；加入时长筛选有助于迎新与清理。

## What Changes

- 成员筛选新增「新成员（7 天）」与「老成员（30 天）」。
- 计数、搜索、排序与 CSV 导出均遵循该筛选。
- 补充中英文标签。
- 复用现有加入分钟数元数据。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：成员加入时长筛选。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。

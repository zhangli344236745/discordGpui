# Proposal

## Why

审计日志只能按类别筛选，管理员难以按成员、动作或详情定位具体操作；日志较多时查找成本高。

## What Changes

- 审计页新增搜索框。
- 搜索匹配操作者、动作与详情，大小写不敏感。
- 搜索与类别筛选叠加；导出使用当前搜索结果。
- 补充中英文占位。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：审计日志搜索。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

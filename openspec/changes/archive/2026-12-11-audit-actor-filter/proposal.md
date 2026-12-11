# Proposal

## Why

审计日志只能搜索操作者名字，缺少点击成员快速查看其全部操作的方式；关键词搜索也会匹配详情，不够精确。

## What Changes

- 点击日志中的操作者可筛选该成员的全部审计记录。
- 新增「筛选: 成员 ×」Chip 清除。
- 操作者筛选与类别、时间范围、关键词叠加。
- 切换服务器清空操作者筛选与关键词。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：审计日志按成员筛选。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

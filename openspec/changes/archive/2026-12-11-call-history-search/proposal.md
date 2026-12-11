# Proposal

## Why

通话记录只能按时间筛选，无法按好友或群组名称快速定位；记录较多时查找不便。

## What Changes

- 通话记录面板新增搜索框。
- 按好友/群组名称大小写不敏感匹配。
- 搜索与时间范围叠加；导出跟随结果。
- 补充中英文占位。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：通话记录搜索。

## Impact

- **客户端**：`app.rs`、`ui/call_history_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

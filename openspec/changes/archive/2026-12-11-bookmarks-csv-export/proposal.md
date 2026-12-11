# Proposal

## Why

消息书签只能在面板查看，无法导出到表格或交接文档；缺少批量留存能力。

## What Changes

- 书签面板新增「导出 CSV」。
- 导出当前搜索过滤后的书签。
- CSV 含服务器、频道/好友、作者、正文、来源类型、保存时长与消息时间。
- 字段转义并压平换行。
- 新增纯函数与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：书签 CSV 导出。

## Impact

- **客户端**：`data/export.rs`、`app.rs`、`ui/chat/bookmarks_panel.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

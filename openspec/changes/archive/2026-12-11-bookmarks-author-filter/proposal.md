# Proposal

## Why

书签支持来源与时间筛选，但无法按作者聚合查看；查找某位成员被保存的消息仍靠搜索。

## What Changes

- 点击书签作者按作者筛选。
- 顶部显示「筛选: 作者 ×」Chip 清除。
- 与搜索、来源、时间筛选叠加；导出跟随结果。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：书签按作者筛选。

## Impact

- **客户端**：`app.rs`、`ui/chat/bookmarks_panel.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

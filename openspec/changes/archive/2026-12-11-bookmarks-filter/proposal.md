# Proposal

## Why

书签只能搜索，无法按来源或保存时间筛选；书签较多时查找低效。

## What Changes

- 书签面板新增「全部 / 频道 / 私信 / 7 天 / 30 天」筛选。
- 与搜索叠加；导出跟随筛选结果。
- 空结果显示原空状态。
- 补充中英文标签复用。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：书签来源与时间筛选。

## Impact

- **客户端**：`app.rs`、`ui/chat/bookmarks_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

# Proposal

## Why

论坛帖子已有标签，但列表只能搜索与排序，无法按标签筛选；话题组织能力不足。

## What Changes

- 帖子列表头部新增标签筛选行。
- 「全部」清除筛选；标签来自当前频道帖子去重。
- 标签筛选与搜索、排序叠加；置顶仍优先。
- 补充中英文标签。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：论坛标签筛选。

## Impact

- **客户端**：`app.rs`、`ui/forum.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。

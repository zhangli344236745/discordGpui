# Proposal

## Why

服务端搜索接口支持 `before` 与 `has_more`，但客户端固定请求 50 条且忽略 `has_more`，
超过 50 条的结果无法访问。另外服务端用 `limit` 同时做「每源取数」和「返回条数」，
单源搜索时 `has_more` 恒为 false，分页实际不可用。

## What Changes

- 服务端：每个来源按 `limit + 1` 取数，合并排序后返回前 `limit` 条，
  `has_more = 总数 > limit`，保证单源与多源都正确。
- 客户端：
  - 新增 `search_has_more` / `search_loading_more`；
  - 首次搜索记录 `has_more`；
  - 「加载更多」以最后一条命中的 `message_id` 作为 `before` 游标继续请求；
  - 追加时按 `message_id` 去重；
  - 结果区底部显示「加载更多 / 加载中…」。
- 补服务端分页测试：5 条命中、limit=2，逐页取完且无重复。

**BREAKING**：无。接口参数与响应字段已存在，仅修正语义。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：搜索结果分页。

## Impact

- **后端**：`api/v1/search.py`、`tests/test_search.py`。
- **客户端**：`app.rs`、`net/api.rs`、`ui/search_center.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e`。

# Proposal

## Why

搜索已支持 from/has/after/before，但无法按频道、提及、置顶或具体日期精确过滤，复杂检索仍需人工翻找。

## What Changes

- 服务端新增操作符：`in:#频道`、`mentions:成员`、`pinned:true|false`、`during:YYYY-MM-DD`。
- `mentions:me` 支持当前用户。
- 客户端搜索解析与高亮支持 `in:`、`mentions:`、`pinned:`；更新语法提示。
- 频道内搜索按频道名过滤，私信搜索忽略 `in:`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：全文搜索高级操作符。

## Impact

- **服务端**：`services/search.py`、pytest。
- **客户端**：`app.rs`、`ui/search_center.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

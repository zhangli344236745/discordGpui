# Proposal

## Why

搜索中心「最近搜索」只能整体清空，无法单独移除某条不再需要的搜索词。

## What Changes

- 最近搜索 chips 增加单独的 × 移除按钮：只移除该条并持久化，不触发搜索，不影响其他记录。
- 新增纯函数移除逻辑与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：最近搜索记录单条移除。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/search_center.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

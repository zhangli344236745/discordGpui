# Proposal

## Why

搜索中心可逐项移除已应用过滤条件，但快捷筛选多个操作符叠加后只能逐个点击；缺少一次清除全部过滤条件的入口。

## What Changes

- 新增纯函数 `strip_search_filters(query)`：移除所有高级操作符 token（from/has/before/after/in/mentions/pinned），保留普通关键词并规整空格。
- 搜索中心已应用过滤条件行新增「清除全部」按钮：清空过滤条件但保留普通关键词，立即重跑搜索。
- 更新测试、文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：搜索中心一键清除全部高级过滤条件。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/search_center.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

# Proposal

## Why

设置页「已静音的通知来源」只能逐条浏览，静音来源较多时无法按来源名称或目标键快速定位。

## What Changes

- 「已静音的通知来源」分区新增「搜索已静音来源」输入框，按展示标签或目标键不区分大小写过滤。
- 无匹配时显示「没有匹配的已静音来源。」；取消静音仍作用于对应来源。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：已静音通知来源搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

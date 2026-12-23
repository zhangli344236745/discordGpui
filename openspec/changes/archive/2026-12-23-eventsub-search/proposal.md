# Proposal

## Why

服务器设置「事件订阅」列表只能逐条浏览，订阅较多时无法按 URL 或事件类型快速定位。

## What Changes

- 事件订阅列表上方新增「搜索事件订阅」输入框，按 URL 或订阅事件名不区分大小写过滤。
- 无匹配时显示「没有匹配的事件订阅。」；删除仍作用于对应订阅。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-bots`：事件订阅列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

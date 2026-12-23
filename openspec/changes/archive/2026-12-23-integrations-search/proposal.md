# Proposal

## Why

服务器设置「机器人 / Webhook」页的机器人与 Webhook 列表只能逐条浏览，数量较多时无法按名称快速定位。

## What Changes

- 机器人列表上方新增「搜索机器人」输入框，按机器人名称不区分大小写过滤。
- Webhook 列表上方新增「搜索 Webhook」输入框，按 Webhook 名称不区分大小写过滤。
- 无匹配时分别显示「没有匹配的机器人。」与「没有匹配的 Webhook。」；撤销仍作用于原索引对应的机器人或 Webhook。
- 新增名称匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-bots`：机器人 / Webhook 列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

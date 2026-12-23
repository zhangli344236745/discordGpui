# Proposal

## Why

服务器设置「保留与法务」页的法务持有列表只能逐条浏览，持有记录较多时无法按目标或备注快速定位。

## What Changes

- 法务持有列表上方新增「搜索法务持有」输入框，按目标类型、目标 ID 或备注不区分大小写过滤。
- 无匹配时显示「没有匹配的法务持有。」；解除仍作用于对应持有记录。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-moderation`：法务持有列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

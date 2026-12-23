# Proposal

## Why

服务器设置「申诉」列表只能逐条浏览，申诉较多时无法按用户、理由或审核意见快速定位。

## What Changes

- 申诉列表上方新增「搜索申诉」输入框，按用户名称、申诉理由或审核意见不区分大小写过滤。
- 无匹配时显示「没有匹配的申诉。」；通过或拒绝仍作用于对应申诉。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：封禁申诉列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

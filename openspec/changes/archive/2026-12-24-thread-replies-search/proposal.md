# Proposal

## Why

话题面板的回复列表只能逐条滚动，回复较多时无法按回复人或正文快速定位。

## What Changes

- 话题面板回复列表上方新增「搜索话题回复」输入框，按回复人或正文不区分大小写过滤。
- 无匹配时显示「没有匹配的回复。」；空话题仍显示「还没有回复，来开个头吧」。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `content-tools`：话题回复搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/thread_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

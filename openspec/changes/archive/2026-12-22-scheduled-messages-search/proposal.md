# Proposal

## Why

定时消息弹层的待发送列表只能滚动查找，待发送消息较多时无法快速定位某条消息。

## What Changes

- 定时消息弹层待发送列表上方新增「搜索定时消息」输入框，按消息正文或附件预览（如“2 个附件”）不区分大小写过滤当前待发送列表。
- 无匹配时显示「没有匹配的定时消息」；搜索不影响编辑、取消与全部取消操作。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `scheduled-messages`：待发送定时消息搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/schedule_dialog.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

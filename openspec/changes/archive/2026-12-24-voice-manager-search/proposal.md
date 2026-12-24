# Proposal

## Why

语音管理面板会列出当前会话的全部语音消息，数量较多时无法按发送者或标签快速定位要处理的语音。

## What Changes

- 语音管理面板列表上方新增「搜索语音消息」输入框，按发送者或标签不区分大小写过滤。
- 无匹配时显示「没有匹配的语音消息。」；勾选、批量转写、复制、标记重要与打包导出仍按消息 ID 生效。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音管理列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/messages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

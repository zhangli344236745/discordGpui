# Proposal

## Why

语音消息逐条操作效率低；频道内批量转写、复制或标记需要反复打开单条卡片。

## What Changes

- 消息区新增「语音管理」入口，列出当前会话全部语音。
- 支持多选、全选/清空。
- 批量转写、复制转写、标记「重要」。
- 仅客户端编排，复用现有单条接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音消息批量管理。

## Impact

- **服务端**：无接口变化。
- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。

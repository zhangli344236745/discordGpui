# Proposal

## Why

连续回听多条语音需要逐条点击；长语音列表无法像音乐一样顺序播放。

## What Changes

- 语音卡片新增「加入播放列表」。
- 列表为空时立即播放；播放结束自动切到下一首。
- 消息区顶部显示播放列表状态，支持下一首与清空。
- 播放列表按会话内存维护，不持久化。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音播放列表。

## Impact

- **服务端**：无接口变化。
- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。

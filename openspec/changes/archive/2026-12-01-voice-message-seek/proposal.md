# Proposal

## Why

语音已支持播放/暂停/续播，但不能拖动定位；长语音需要等待或反复暂停。

## What Changes

- 波形区域支持拖动 seek：按拖动位置计算比例并跳转。
- 播放中 seek 立即重建播放句柄并从新位置继续。
- 暂停中 seek 只更新位置，恢复时从新位置开始。
- 使用 `generation` 防止旧 ticker 干扰。
- 进度与波形着色同步更新。

**BREAKING**：无。仅客户端交互。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息拖动定位。

## Impact

- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e。

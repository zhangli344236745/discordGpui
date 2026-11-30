# Proposal

## Why

管理员在语音频道静音某人后，服务端会静音 LiveKit 轨道并广播，但被静音端本地仍显示麦克风开启，状态不一致，也会继续尝试采集。

## What Changes

- 客户端处理 `VOICE_STATE_UPDATE` 时识别自己的参与者记录。
- 服务端标记本端 `mic=false` 且本地仍开麦时，自动关闭麦克风并发送 `SetMic(false)`。
- 服务端取消静音不自动开麦，避免未经用户同意恢复采集；用户可手动开麦。

**BREAKING**：无。复用现有语音状态事件。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：被管理员静音时本端同步关闭麦克风。

## Impact

- **客户端**：`app.rs`。
- **验证**：cargo test、client-e2e。

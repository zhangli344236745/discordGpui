# Proposal

## Why

语音频道里有人开始共享屏幕或开启摄像头时，用户只能从参与者图标的瞬时变化察觉；语音房间收起时更容易错过共享开始。

## What Changes

- 对比前后 `VOICE_STATE_UPDATE` 参与者状态，检测远端共享/摄像头从未开启到开启。
- 有人开始共享时显示提示并自动展开语音房间；停止共享、开启摄像头显示提示。
- 语音房间标题下增加聚合状态：`共享 N`、`摄像头 N`（含本端）。
- 不使用普通状态事件重复提示，只有真实状态变化才触发。

**BREAKING**：无。纯客户端提示与展示。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：频道内媒体状态提示。

## Impact

- **客户端**：`app.rs`、`ui/voice_room.rs`。
- **验证**：cargo test、client-e2e。

# Proposal

## Why

群通话浮窗已支持屏幕共享暂停/恢复，但频道语音房间仍只有「共享/停止」：临时遮挡内容只能停止并重新选择目标，两个入口行为不一致。

## What Changes

- 频道语音房间控制条在共享中显示「暂停」，暂停后显示「恢复」。
- 复用群通话的暂停/恢复实现：保留上次共享目标，恢复无需重新选择。
- 暂停期间向服务端上报 `screen=false`，底部状态和参与者保持一致。

**BREAKING**：无。仅客户端 UI 入口复用既有指令。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：频道语音屏幕共享暂停/恢复。

## Impact

- **客户端**：`ui/voice_room.rs`，复用 `app.rs` 的 `toggle_screen_pause`。
- **验证**：cargo test、client-e2e。

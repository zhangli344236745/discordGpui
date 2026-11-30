# Proposal

## Why

频道语音与群通话已支持屏幕共享暂停/恢复，私信通话仍只能开/停；用户在私信通话中临时遮挡内容时需要重新选择共享目标，三个入口体验不一致。

## What Changes

- 私信通话浮窗在共享时显示「暂停」，暂停后显示「恢复」，共享按钮变为「停止」。
- 复用统一 `toggle_screen_pause`：保留目标、停止发布、按需恢复。
- 暂停时 `call.screen_sharing=false` 并同步服务端，避免对方仍显示共享中；恢复时重新置 true。
- 关闭私信通话摄像头时真正停止仍在发布的共享轨道（修复只改本地状态的问题）。

**BREAKING**：无。仅客户端行为与既有 `/voice/set-state` 同步。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：私信通话屏幕共享暂停/恢复。

## Impact

- **客户端**：`app.rs`、`ui/dm_call_panel.rs`。
- **验证**：cargo test、client-e2e。

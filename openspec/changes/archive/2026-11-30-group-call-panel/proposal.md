# Proposal

## Why

群通话 v1 只有标题栏状态与加入/离开，没有画面宫格、摄像头/屏幕共享入口，视频通话体验不完整。

## What Changes

- 新增群通话浮窗（仅群聊且有 active 通话时显示）：
  - 已连接且有视频帧：2 列宫格展示最多 6 路画面，超出提示数量；
  - 无画面：展示参与者头像列表；
  - 未连接：显示「加入通话」。
- 控制项：麦克风、摄像头（视频通话）、屏幕共享、离开、结束（发起人/群主）。
- 新增群通话摄像头开关与屏幕共享入口，复用现有语音引擎与 video_frames。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：群通话画面与控制。

## Impact

- **客户端**：`ui/chat/group_call_panel.rs`、`app.rs`、`ui/chat/mod.rs`。
- **验证**：`cargo test`、client-e2e。

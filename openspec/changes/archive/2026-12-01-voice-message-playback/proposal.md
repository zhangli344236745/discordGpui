# Proposal

## Why

语音卡片点击只能播放，不能停止，也没有进度；用户无法判断播放位置，重复点击会重叠播放。

## What Changes

- 新增可控播放句柄：保存 afplay 子进程，可停止。
- 语音卡片点击切换播放/停止；播放中图标变为停止。
- 波形按播放进度着色，200ms 刷新，结束自动复位。
- 同一时间只播放一条语音消息。

**BREAKING**：无。仅客户端播放行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息播放状态与进度。

## Impact

- **客户端**：`ui/sound.rs`、`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e。

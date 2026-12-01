# Proposal

## Why

语音消息录制此前只在 macOS 可用；Windows/Linux 用户无法录制，播放也仅 macOS。

## What Changes

- 录制根据平台选择 ffmpeg 输入后端：
  - macOS `avfoundation :0`
  - Windows `dshow audio=Microphone`
  - Linux `pulse default`
- 支持 `DGPUI_VOICE_INPUT="格式|设备"` 覆盖设备。
- 播放统一走 `afplay`（macOS）或 `ffplay`（Windows/Linux）。
- 增加输入参数解析单元测试与文档。

**BREAKING**：无。仅平台默认值。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：跨平台语音消息录制与播放。

## Impact

- **客户端**：`voice/record.rs`、`ui/sound.rs`、README/差距文档。
- **验证**：cargo test、build-voice、client-e2e。

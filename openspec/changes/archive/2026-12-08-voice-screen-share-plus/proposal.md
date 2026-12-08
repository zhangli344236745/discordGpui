# Proposal

## Why

屏幕共享目前固定 15fps，且只发送画面，不发送系统声音；讲解视频、游戏或音乐时对方听不到内容。帧率与音频也无法持久化。

## What Changes

- 新增 10 / 15 / 30 fps 三档共享帧率，同时作用于原生采集间隔与发布编码。
- 新增「共享系统音频」开关，macOS 13+ 通过 ScreenCaptureKit 采集系统 PCM。
- 系统音频以独立 `ScreenshareAudio` 轨道发布，48kHz 立体声。
- 停止共享时一并取消音频轨道；弱网重发视频时音频保持。
- 系统音频不可用时自动回退为纯视频，不影响共享。
- 帧率与音频开关持久化，重连后恢复。
- 设置页新增屏幕共享帧率与系统音频入口。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：屏幕共享帧率与系统音频。

## Impact

- **客户端**：`native/screen_capture.*`、`src/voice/screen.rs`、`src/voice/mod.rs`、`src/app.rs`、`src/data/persist.rs`、`src/ui/settings/pages.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/voice-e2e.sh`（含 30fps 与系统音频）、`scripts/client-e2e.sh`、`openspec validate --all --strict`。

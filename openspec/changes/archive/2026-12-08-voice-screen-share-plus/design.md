# Design

## 帧率

- `ScreenFps::{Low, Standard, High}` 对应 10/15/30fps。
- 原生：`SCStreamConfiguration.minimumFrameInterval = 1 / fps`。
- 发布：`video_encoding` 的 `max_framerate` 使用同一档位。
- 弱网降档只降低码率，不改变用户选择的采集帧率上限。
- 切换帧率在下次开始共享时生效；正在共享时可停止后重开。

## 系统音频

- `SCStreamConfiguration.capturesAudio = YES`、`excludesCurrentProcessAudio = YES`、`sampleRate=48000`、`channelCount=2`。
- 同一 `SCStream` 挂载 `SCStreamOutputTypeAudio`。
- 原生把 PCM 转成交错 int16（兼容 float32/int16、平面/交错）。
- Rust 回调写入有界通道，异步任务切成 10ms 帧（480 样本 × 2 声道）后写入 `NativeAudioSource`。
- 发布独立音频轨道，`TrackSource::ScreenshareAudio`。
- 音频输出挂载失败时只共享视频，并在日志中说明。

## 生命周期

- `ScreenAudio` 与视频轨道同存于 `LocalVideo`。
- 停止共享：依次取消视频与音频轨道。
- 弱网重发视频轨道时保留音频轨道与采集源。
- 屏幕会话 Drop 时清空 PCM 发送端，异步任务自然退出。

## 取舍

- 区域选择（拖拽选区）留待后续 change。
- 暂不提供应用级音量混合或音频降噪。
- 系统音频需要 macOS 13+；更旧系统自动回退纯视频。

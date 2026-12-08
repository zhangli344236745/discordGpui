# Design

## 原生采集

- `native/mic_test.mm` 使用 `AVAudioEngine.inputNode` 安装 tap。
- 权限检查与摄像头一致：`AVCaptureDevice` 授权，未决定时阻塞等待系统弹窗。
- 电平按 RMS 映射到 0–100，原生回调交给 Rust 有界通道。
- 同时通过 `AVAudioFile` 写 WAV（Linear PCM 16-bit），停止时移除 tap、停止 engine 并释放文件，确保尾部落盘。

## Rust 封装

- `voice::mic::MicSession` 管理原生句柄与电平通道，Drop/stop 都会清理。
- `voice::MicTestSession` 统一 API：
  - macOS + voice feature：原生 WAV；
  - 其他构建：ffmpeg Recorder。
- 停止时校验时长与文件大小，空文件返回「没有录到声音」。

## 验证

- client-e2e 的麦克风场景在 macOS 构建中直接完成录音；开发版与打包 App 都能拿到真实 WAV。
- 打包 App 实测：3 秒录音、54 万字节、ffprobe 时长 3.05 秒。

## 取舍

- 原生路径只用于麦克风测试；语音消息仍走 ffmpeg（Opus 编码）。
- 非 macOS 保持 ffmpeg 回退。

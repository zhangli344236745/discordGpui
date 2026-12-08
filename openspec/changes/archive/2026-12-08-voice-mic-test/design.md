# Design

## 录音

- 复用 `voice::record::Recorder`（ffmpeg + Opus + 实时 PCM 电平）。
- 测试录音独立于语音消息草稿，写入系统临时目录。
- 自动停止上限默认 10 秒；调试可用 `DISCORD_MIC_TEST_SECONDS` 缩短。
- `Recorder::Drop` 结束 ffmpeg，避免离开设置页后继续占用麦克风。
- stderr 由后台线程收集；空文件时把最后一条错误并入提示。

## UI

- 设置页「麦克风测试」：
  - 状态：未开始 / 录音中 N 秒 / 已录制时长与峰值；
  - 20 段电平条；
  - 开始/停止按钮；
  - 完成后可回放。
- 与语音消息录制互斥：任一侧开始时检查另一侧状态。

## 权限

- 打包 App 的 Info.plist 已包含 `NSMicrophoneUsageDescription`。
- 直接运行开发版二进制时，macOS TCC 可能拒绝子进程 ffmpeg 访问麦克风；此时测试会给出「没有录到声音」提示，需要在系统设置授权或使用打包 App 验证。

## 取舍

- 测试固定使用系统默认麦克风，不与 LiveKit 设备选择联动（ffmpeg 设备索引无法可靠映射）。
- 不保存测试文件到用户目录。

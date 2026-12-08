# Proposal

## Why

语音消息录制仍由 ffmpeg 子进程直接采集麦克风。打包 App 中 TCC 授权属于应用本身，子进程可能拿不到音频，导致消息录制失败；这与刚修复的麦克风测试问题一致。

## What Changes

- macOS 语音消息录制改为应用进程内原生采集 WAV。
- 停止后使用 ffmpeg 只做 **WAV → Ogg Opus** 文件转换，不再访问麦克风。
- 波形、时长、预览、上传流程保持不变；预览文件仍是 Ogg Opus。
- 取消录制、转换失败、空录音都有清理与错误提示。
- 非 macOS 或未启用 voice feature 时继续使用 ffmpeg 直接录制。
- client-e2e 增加「录音 → 转换 → 预览就绪」场景。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音消息原生采集与文件转换。

## Impact

- **客户端**：`src/voice/record.rs`、`src/voice/mic_test.rs`、`src/app.rs`、`scripts/client-e2e.sh`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（语音消息就绪）、打包 App 实测、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。

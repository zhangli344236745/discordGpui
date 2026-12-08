# Proposal

## Why

麦克风测试原先通过 ffmpeg 子进程录音。打包 App 中 TCC 授权属于应用本身，子进程拿不到麦克风数据，测试只能得到空文件；开发版直接运行也受同样限制。

## What Changes

- macOS 新增应用进程内麦克风采集（AVAudioEngine），使用应用自己的麦克风授权。
- 实时电平由原生回调送入 GPUI，录音写入 WAV，停止时显式收尾。
- 非 macOS 或未启用 voice feature 时继续回退 ffmpeg Recorder。
- 原生采集与录音文件校验：空文件、过短录音给出明确错误。
- 打包 App 中已验证 3 秒 WAV 录制成功。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：麦克风测试改为进程内采集。

## Impact

- **客户端**：`native/mic_test.*`、`build.rs`、`src/voice/mic.rs`、`src/voice/mic_test.rs`、`src/voice/record.rs`、`src/app.rs`、`src/ui/settings/pages.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（原生录音完成）、打包 App 实测、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。

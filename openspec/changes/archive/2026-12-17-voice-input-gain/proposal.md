# Proposal

## Why

「输入音量」设置目前只改 UI 数值，不会影响语音消息录制；「输出音量」也未作用于麦克风测试回放与语音消息预览，音频音量设置仍不完整。

## What Changes

- 语音消息录制的 ffmpeg 滤镜链与 WAV→Ogg 转换应用 `input_volume`（0–100）增益。
- `sound::play_local` 支持音量参数：麦克风测试回放与本地语音消息预览应用 `output_volume`。
- 更新 OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：输入音量作用于语音消息录制，输出音量作用于本地预览回放。

## Impact

- **服务端**：无接口变更。
- **客户端**：`ui/sound.rs`、`voice/record.rs`、`voice/mic_test.rs`、`app.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。

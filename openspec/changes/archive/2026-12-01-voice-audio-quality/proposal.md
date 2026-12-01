# Proposal

## Why

语音消息目前为 AAC/m4a 64kbps，无降噪/增益，最长 5 分钟；Discord 使用 Ogg Opus 并对语音做基础处理。音质与时长仍有明显差距。

## What Changes

- 编码改为 Ogg Opus 64kbps VBR。
- 录制链加入 `highpass=80`、`lowpass=8000`、`afftdn` 降噪、`dynaudnorm` 动态增益。
- 实时 PCM 输出同样经过处理。
- 最长录制从 5 分钟提升到 10 分钟。
- 上传 MIME 改为 `audio/ogg`。
- 文档与差距表更新。

**BREAKING**：无。服务端仍按音频附件存储。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-media`：语音编码、降噪与 10 分钟时长。

## Impact

- **客户端**：`voice/record.rs`、`app.rs`、输入栏文案。
- **验证**：cargo test、build-voice、client-e2e、ffmpeg 合成音频冒烟。

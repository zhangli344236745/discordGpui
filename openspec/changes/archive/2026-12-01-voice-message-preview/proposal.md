# Proposal

## Why

当前语音消息停止后立即上传发送，不能试听、删除或确认；录音没有计时与取消，也无法知道已录多久。Discord 的录制体验需要预览与可控发送。

## What Changes

- 录制最长 5 分钟，实时显示秒数。
- 录音中可取消；停止后进入预览，不自动发送。
- 预览支持本地试听、删除、发送。
- 停止后用 ffmpeg 提取 RMS 波形（32 段），随消息保存并在卡片显示。
- 频道/群组协议新增 `voice_waveform`；私信 payload 同步携带。

**BREAKING**：无。`voice_waveform` 为可选 additive 字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息录制预览、取消与波形。

## Impact

- **后端**：`schemas/message.py`、`messages.py`、`group_dms.py`。
- **客户端**：`voice/record.rs`、`app.rs`、输入栏、消息卡片、DTO/API/水合。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。

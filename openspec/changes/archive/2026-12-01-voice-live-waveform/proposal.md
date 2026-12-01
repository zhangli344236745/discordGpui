# Proposal

## Why

录音时只有计时，没有实时音量/波形反馈；用户无法确认麦克风是否工作、音量是否合适。

## What Changes

- ffmpeg 录制同时输出 8kHz mono PCM 到 stdout。
- 后台线程按块计算 RMS，转换为 0–100 电平。
- 客户端保留最近 48 个电平，输入栏实时绘制波形。
- 停止/取消后清空实时波形，使用最终音频生成消息波形。
- 增加 PCM 电平单元测试。

**BREAKING**：无。仅客户端录制反馈。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-media`：录制中的实时波形。

## Impact

- **客户端**：`voice/record.rs`、`app.rs`、`ui/chat/composer.rs`。
- **验证**：cargo test、build-voice、client-e2e。

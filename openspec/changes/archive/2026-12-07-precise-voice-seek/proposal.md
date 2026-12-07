# Proposal

## Why

语音消息拖动定位使用 ffplay 的关键帧 seek，长音频偏移明显，回听细节时需要反复微调。

## What Changes

- 拖动到非零位置时，先用 ffmpeg 在 `-i` 之后执行 `-ss` 精确裁剪。
- 裁剪输出 Opus 临时文件再播放，避免 WAV 体积。
- ffmpeg 不可用时回退原有 ffplay `-ss` 行为。
- 播放结束清理临时文件。
- 增加参数顺序单元测试。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音消息采样级定位。

## Impact

- **服务端**：无接口变化。
- **客户端**：`ui/sound.rs`、`app.rs`（沿用现有播放状态）。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。

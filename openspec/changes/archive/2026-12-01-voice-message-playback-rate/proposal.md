# Proposal

## Why

语音消息已能播放、暂停、续播与拖动定位，但长语音只能按原始速度收听。Discord 语音消息支持变速播放，当前体验仍有差距。

## What Changes

- 语音卡片新增播放速度按钮，可在 0.5× / 1× / 1.5× / 2× 间循环。
- 播放中切换速度时，从当前听到的位置按新速度继续，不回到开头。
- 暂停中切换速度只更新下次恢复速度，保持暂停位置。
- 速度参与播放进度计算、波形进度与结束判断，保证显示与音频同步。
- 播放子进程使用 ffplay `atempo` 滤镜，覆盖 macOS/Linux/Windows。

**BREAKING**：无。仅客户端行为，协议不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息播放速度。

## Impact

- **客户端**：`app.rs`、`ui/chat/messages.rs`、`ui/sound.rs`。
- **验证**：cargo test、cargo check、build-voice、client-e2e、`openspec validate --all --strict`。

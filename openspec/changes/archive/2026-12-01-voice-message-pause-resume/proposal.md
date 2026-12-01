# Proposal

## Why

语音消息只能播放或停止，暂停后会从头播放；长语音无法从中断处继续，体验仍与 Discord 有差距。

## What Changes

- 播放状态记录 `position_ms`、开始时间与可控句柄。
- 再次点击同一语音：播放中暂停并保存位置；暂停中从位置继续。
- 使用 ffplay `-ss` 从保存位置开始播放。
- 切换消息会停止旧语音；播放结束自动清空。
- 进度按位置 + 实时偏移计算，波形继续着色。

**BREAKING**：无。仅客户端播放状态。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-media`：语音消息暂停/续播。

## Impact

- **客户端**：`app.rs`、`ui/sound.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e。

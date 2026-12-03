# Proposal

## Why

语音消息已支持 0.5×–2× 变速，但速度只保存在当前会话。重启客户端后回到 1×，与 Discord 记住用户偏好的体验不一致。

## What Changes

- 偏好文件新增 `voice_playback_rate`（百分比整数）。
- 切换速度时自动写入偏好；启动时校验并恢复支持档位。
- 非法或未知值回退到 1×。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音播放速度持久化。

## Impact

- **客户端**：`data/persist.rs`、`app.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

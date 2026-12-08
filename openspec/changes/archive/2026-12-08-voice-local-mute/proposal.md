# Proposal

## Why

某个参与者环境嘈杂或音量过大时，用户只能请求对方静音，无法只在自己这边降低影响。LiveKit Rust ADM 当前没有逐轨道音量接口，但提供了远端音频轨道的启用/禁用能力，可先落地「本地静音」。

## What Changes

- 新增逐参与者「本地静音」：只影响本机播放，不改变服务端或他人听到的状态。
- 语音房间参与者行新增耳机按钮；静音时高亮并显示「本地静音」。
- 静音状态持久化，连接语音时自动恢复。
- 新订阅的远端音频按已保存状态立即禁用/启用。
- 语音 e2e 启动第二个客户端，验证远端音频订阅与本地静音生效。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：逐用户本地静音。

## Impact

- **客户端**：`src/voice/mod.rs`、`src/app.rs`、`src/data/persist.rs`、`src/ui/voice_room.rs`、`scripts/voice-e2e.sh`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/voice-e2e.sh`（双客户端）、`scripts/client-e2e.sh`、`pytest`、`openspec validate --all --strict`。

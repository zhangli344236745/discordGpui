# Proposal

## Why

语音引擎重连或网关断线恢复后，参与者列表与治理权限可能停留在旧状态；当前只在网关 `READY` 时刷新参与者，语音引擎自身重连不拉取，权限也不会自动更新。

## What Changes

- 语音引擎 `Reconnected` 事件触发 `resync_voice`。
- `resync_voice` 刷新参与者的同时重新拉取治理权限。
- 网关 `READY`（含 gap 恢复）继续复用同一路径，保证语音状态与会话状态一起校准。

**BREAKING**：无。复用现有刷新逻辑。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音状态断线补偿。

## Impact

- **客户端**：`app.rs`。
- **验证**：cargo test、client-e2e。

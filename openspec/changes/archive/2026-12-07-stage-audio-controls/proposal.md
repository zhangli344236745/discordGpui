# Proposal

## Why

Stage 已有主题、发言者与上麦申请，但发言者无法直接控制麦克风，席位变更也不会同步 LiveKit 静音状态，实际无法作为语音舞台使用。

## What Changes

- 加入 Stage 听众时服务端将音频轨静音。
- 晋升发言者时解除静音；降为听众时重新静音。
- 客户端发言者显示麦克风开关，晋升时自动开启、降级时自动关闭。
- 结束 Stage 自动离开语音房间。
- 测试用 mock 验证静音调用。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：Stage 音频控制。

## Impact

- **服务端**：`api/v1/stage.py`、pytest。
- **客户端**：`app.rs`、`ui/stage.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

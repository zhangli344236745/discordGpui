# Proposal

## Why

通话结束后聊天里没有任何痕迹，用户只能去历史面板回看；对方也无法在会话中直接看到通话结果或一键回拨。

## What Changes

- 服务端在私信通话结束/拒绝、群组通话结束时写入 `type=call` 消息。
- 消息 payload 包含通话 ID、语音/视频、结果、时长与参与者。
- 同一通话使用唯一 `client_nonce`，重复挂断不会重复写卡。
- 客户端把 `type=call` 渲染为通话摘要卡片：
  - 语音/视频图标；
  - 已结束/已拒绝/未接听；
  - 停留时长与参与者；
  - 「回拨」按钮。
- 回拨在私信发起对应通话，在群组加入/发起群组通话。
- 旧消息与旧快照保持兼容。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：消息级通话摘要与回拨。

## Impact

- **服务端**：`api/v1/calls.py`、`api/v1/group_dms.py`、pytest。
- **客户端**：`src/data/models.rs`、`src/data/persist.rs`、`src/net/hydrate.rs`、`src/ui/chat/messages.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`openspec validate --all --strict`。

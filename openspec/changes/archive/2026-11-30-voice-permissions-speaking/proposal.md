# Proposal

## Why

频道语音的静音/移出按钮对所有成员可见，普通成员点击后才收到 403；语音房间列表也没有发言高亮，难以判断谁在说话。

## What Changes

- 新增 `GET /channels/{id}/voice/permissions`，返回当前用户是否拥有 `MANAGE_CHANNELS`。
- 客户端加入语音、重连后拉取权限；无权限时隐藏静音与移出按钮，仅保留状态展示。
- 离开语音时清空权限状态，避免带到下一个频道。
- 语音房间参与者列表与「你」按 `active_speakers` 高亮发言者。

**BREAKING**：无。新接口与客户端状态均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：频道语音治理权限预判与发言高亮。

## Impact

- **后端**：`api/v1/voice.py`。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/voice_room.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。

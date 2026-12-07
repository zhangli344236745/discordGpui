# Proposal

## Why

语音消息缺少可检索的语义标记，长会话里难以快速找出待办、重要或已处理内容。

## What Changes

- 语音消息 payload 新增 `tags`，最多 4 个、每个 ≤12 字。
- 新增 `PUT /messages/{id}/voice-tags`，作者或 `MANAGE_MESSAGES` 可编辑。
- 客户端语音卡片显示标签 chips，并提供预设标签选择。
- 标签变更广播 `MESSAGE_UPDATE`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音消息标签。

## Impact

- **服务端**：`schemas/message.py`、`api/v1/messages.py`、pytest。
- **客户端**：`data/models.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/chat/messages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

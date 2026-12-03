# Proposal

## Why

自动转录是语音消息最后一项主要可访问性差距。没有文字版本时，嘈杂环境、听力障碍或无法播放音频的用户无法理解语音内容。

## What Changes

- 新增可配置的 OpenAI 兼容 STT 服务配置：`STT_BASE_URL`、`STT_API_KEY`、`STT_MODEL`、`STT_LANGUAGE`。
- 新增 `POST /messages/{id}/transcribe`，支持频道、私信与群组语音消息。
- 转录结果缓存到消息 payload，并通过 `MESSAGE_UPDATE` 广播。
- 客户端语音卡片新增「转写」按钮，显示转录文本；已缓存时直接返回。
- 未配置 STT 时返回 501，并在界面提示。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息自动转录。

## Impact

- **服务端**：`config.py`、`services/transcription.py`、`api/v1/transcription.py`、pytest。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/chat/messages.rs`。
- **验证**：pytest（mock STT）、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

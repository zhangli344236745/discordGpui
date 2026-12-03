# Proposal

## Why

消息翻译是基础聊天剩余缺口。面对多语言社区，成员需要在不离开会话的情况下理解消息。

## What Changes

- 新增可配置 OpenAI 兼容翻译服务：`TRANSLATE_BASE_URL`、`TRANSLATE_API_KEY`、`TRANSLATE_MODEL`。
- 新增 `POST /messages/{id}/translate`，支持频道、私信与群组消息。
- 译文缓存到消息 payload，并广播消息更新。
- 客户端消息菜单新增「翻译消息」，按界面语言翻译并显示在正文下方。
- 未配置时返回 501，客户端提示。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `content-tools`：消息翻译。

## Impact

- **服务端**：`config.py`、`services/translation.py`、`api/v1/translation.py`、pytest。
- **客户端**：`data/models.rs`、`data/persist.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/chat/message_menu.rs`、`ui/chat/messages.rs`。
- **验证**：pytest（mock 翻译）、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

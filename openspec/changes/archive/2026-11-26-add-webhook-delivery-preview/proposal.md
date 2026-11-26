# Proposal

## Why

投递条数和时间能说明 Webhook 在工作，但排查时还需要知道「最后发的是什么」。让管理员不用切到
频道里翻消息，就能确认内容是否正确。

## What Changes

- Webhook 列表追加 `last_delivery_preview`：最近一条投递消息的正文摘要，去换行并截断 80 字。
- 管理页在统计行下显示「最近：内容摘要」，超长省略。
- 仍不新增表字段：复用 `payload.webhook_id` 聚合，按最大消息 id 取最新内容。

**BREAKING**：无。仅新增响应字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充 Webhook 最近投递预览。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。

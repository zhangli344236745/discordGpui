# Proposal

## Why

管理页现在能看到最近一条投递内容，但排查「刚才连续几次推送是否都到了」仍需要回到频道翻历史。
需要在不离开设置页的情况下看到最近几条投递。

## What Changes

- Webhook 列表追加 `recent_deliveries`：最多 5 条，新到旧，含消息 id、去换行的 80 字摘要与时间。
- 用窗口函数按 `payload.webhook_id` 分区取每组的 `row_number() <= 5`，一次查询返回所有
  Webhook 的最近投递。
- 管理页在「已投递 N 条 · 最近 HH:MM」下方列出最近 5 条：时间 + 单行摘要。

**BREAKING**：无。仅新增响应字段，旧客户端忽略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充「Webhook 最近投递历史」要求。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。

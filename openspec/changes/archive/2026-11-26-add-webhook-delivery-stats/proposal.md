# Proposal

## Why

服务器设置里的 Webhook 列表只显示名称与目标频道，无法判断它是否真的在工作；排查「CI 没发
消息」时只能翻频道历史或查库。

## What Changes

- `GET /servers/{id}/webhooks` 增加追加字段：`delivery_count`、`last_delivery_at`，
  按消息 `payload.webhook_id` 聚合统计（不含已删除消息）。
- 管理页每条 Webhook 显示「已投递 N 条 · 最近 HH:MM」，从未投递显示「尚未投递」。
- 统计为只读计算，不新增表字段和迁移。

**BREAKING**：无。仅新增响应字段，老客户端忽略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充「Webhook 投递统计」要求。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。

# Proposal

## Why

Bot 管理页只显示名称和创建时间，无法判断 Bot 是否还在工作；排查「机器人没回消息」时只能翻频道。

## What Changes

- `GET /servers/{id}/bots` 追加 `message_count`、`last_active_at`、`last_active_preview`。
- 统计范围限定该服务器频道内、未删除、由该 Bot 账号发出的消息。
- 管理页每条 Bot 显示「已发 N 条 · 最近 HH:MM」与最近内容摘要；从未发言显示「尚未发消息」。
- 不新增表字段或迁移，沿用消息表聚合。

**BREAKING**：无。仅新增响应字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充「Bot 最近活动」要求。

## Impact

- **后端**：`server/app/api/v1/bots.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`cargo test`、`client-e2e.sh`。

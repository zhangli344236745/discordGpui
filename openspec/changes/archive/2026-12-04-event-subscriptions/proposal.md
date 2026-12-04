# Proposal

## Why

服务器只能接收 Webhook 消息，无法把 Gateway 事件推送给外部 Bot/自动化。事件订阅是 Bot 生态的主要缺口。

## What Changes

- 新增服务器事件订阅：URL、HMAC 密钥、可选事件过滤、启用状态。
- 后台每 2 秒按 GatewayEvent 游标顺序投递，附 `X-DGPUI-Signature`。
- 记录最后一次投递状态与错误；至少一次事件按游标推进。
- 服务器设置新增「事件订阅」页。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：服务器事件订阅。

## Impact

- **服务端**：`models/integration.py`、`api/v1/event_subscriptions.py`、`services/event_delivery.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/*`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

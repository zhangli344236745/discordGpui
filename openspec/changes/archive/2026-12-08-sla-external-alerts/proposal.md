# Proposal

## Why

SLA 降级目前只发送应用内通知，管理员不在线时仍会错过；需要邮件或外部 Webhook 通知。

## What Changes

- 新增 `SLA_ALERT_WEBHOOK_URL`、`SLA_ALERT_WEBHOOK_SECRET`、`SLA_ALERT_EMAIL_ENABLED`。
- 降级/恢复时向平台管理员邮箱发送邮件。
- 可选向 Webhook POST JSON，并附 HMAC-SHA256 签名。
- 运维文档补充配置说明。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-operations`：SLA 外部告警通道。

## Impact

- **服务端**：`config.py`、`services/health_monitor.py`、pytest。
- **客户端**：无接口变化。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。

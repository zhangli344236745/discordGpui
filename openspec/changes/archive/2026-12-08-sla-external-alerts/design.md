# Design

## 邮件

- 平台管理员邮箱命中 `PLATFORM_ADMIN_EMAILS`；
- 使用现有 mailer 后端（log/smtp）；
- `SLA_ALERT_EMAIL_ENABLED=false` 可关闭。

## Webhook

POST JSON：

```json
{"event":"sla.degraded|sla.recovered","incident_id":"...","title":"...","detail":"...","minutes":0}
```

配置 secret 时附 `X-DGPUI-Signature: sha256=<hmac>`。失败只记日志，不影响采样。

## 取舍

- 不重试外呼，下一状态变化会再次触发；
- 不提供短信；
- 与应用内通知并行发送。

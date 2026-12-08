# Spec Delta

## ADDED Requirements

### Requirement: SLA 外部告警

系统 SHALL 支持通过邮件与 Webhook 发送 SLA 告警。

#### Scenario: 降级邮件

- **WHEN** 服务进入降级且邮件未关闭
- **THEN** 平台管理员收到降级邮件

#### Scenario: 恢复邮件

- **WHEN** 服务恢复
- **THEN** 平台管理员收到恢复邮件

#### Scenario: Webhook 降级

- **WHEN** 配置 Webhook URL 且服务降级
- **THEN** POST `sla.degraded` JSON

#### Scenario: Webhook 恢复

- **WHEN** 服务恢复
- **THEN** POST `sla.recovered` JSON，包含持续分钟

#### Scenario: 签名

- **WHEN** 配置 Webhook secret
- **THEN** 请求携带 HMAC-SHA256 签名头

#### Scenario: 外呼失败

- **WHEN** 邮件或 Webhook 不可用
- **THEN** 采样与事件记录继续，不重复通知

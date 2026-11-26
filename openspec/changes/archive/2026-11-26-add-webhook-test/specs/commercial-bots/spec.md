# Spec Delta

## ADDED Requirements

### Requirement: Webhook 测试投递

管理员 SHALL 能在服务器设置里让指定 Webhook 向绑定频道发送一条测试消息，用于验证配置，且无需暴露 Webhook token。

#### Scenario: 发送测试消息

- **WHEN** 管理员点击某 Webhook 的「测试」
- **THEN** 该频道收到一条由 Webhook Bot 发出的「Webhook 测试消息」，消息带 BOT 徽标与 via 来源

#### Scenario: 统计更新

- **WHEN** 测试消息发送成功
- **THEN** 该 Webhook 的投递数 +1，最近投递时间与最近 5 条历史同步更新

#### Scenario: 权限与撤销

- **WHEN** 非 MANAGE_SERVER 用户调用，或 Webhook 已撤销
- **THEN** 分别返回 403 / 404，不产生消息

#### Scenario: 限流

- **WHEN** 短时间内连续点击测试
- **THEN** 超过 Webhook 限流后返回 429，客户端提示失败原因

# Spec Delta

## ADDED Requirements

### Requirement: 未处理错误聚合与告警

服务端 MUST 聚合未处理错误、保留有限条数，并在配置后推送告警；错误上报失败 MUST NOT 影响原错误响应。

#### Scenario: 相同错误聚合

- **WHEN** 同一路径抛出相同类型与消息的异常两次
- **THEN** `error_events` 只有一个指纹，count 为 2

#### Scenario: 运维查询

- **WHEN** 携带正确 `X-Ops-Token` 请求 `/ops/errors`
- **THEN** 返回最近 50 条聚合错误与请求/追踪 id

#### Scenario: 未授权查询

- **WHEN** 未配置 OPS_TOKEN 或 token 错误
- **THEN** 返回 404，不泄露错误信息

#### Scenario: 告警冷却

- **WHEN** 同一指纹在冷却期内再次发生
- **THEN** 不重复推送 Webhook

#### Scenario: 上报失败

- **WHEN** 错误入库或 Webhook 调用失败
- **THEN** 原始 500 响应仍正常返回

#### Scenario: 保留上限

- **WHEN** 错误条目超过 `ERROR_EVENT_LIMIT`
- **THEN** 删除最久未出现的记录

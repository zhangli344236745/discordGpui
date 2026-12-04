# Spec Delta

## ADDED Requirements

### Requirement: 服务器事件订阅

管理员 SHALL 能配置服务器事件订阅；服务端 MUST 按事件游标顺序签名投递。

#### Scenario: 创建订阅

- **WHEN** 管理员提交合法 URL 与至少 16 位密钥
- **THEN** 订阅启用并出现在列表

#### Scenario: 投递事件

- **WHEN** 服务器产生新的 GatewayEvent
- **THEN** 后台把事件 POST 到 URL，并带 `X-DGPUI-Signature`

#### Scenario: 事件过滤

- **WHEN** 订阅只包含 `MESSAGE_CREATE`
- **THEN** 其他事件只推进游标不投递

#### Scenario: 失败

- **WHEN** 外部 URL 返回 500 或超时
- **THEN** 记录状态与错误，游标继续推进

#### Scenario: 删除

- **WHEN** 管理员删除订阅
- **THEN** 后续事件不再投递

#### Scenario: 数量限制

- **WHEN** 已有 10 个订阅仍创建
- **THEN** 返回 400

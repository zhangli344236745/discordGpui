# Spec Delta

## ADDED Requirements

### Requirement: WebPush 真实投递

系统 SHALL 在配置 VAPID 后把新通知异步投递到用户已注册的 WebPush 端点，并清理失效端点；未配置时 MUST 保持只保存端点。

#### Scenario: 已配置投递

- **WHEN** 用户注册有效端点且服务端配置了 VAPID 私钥
- **THEN** 新通知提交后向该端点发送包含 title/body/kind/target 的 JSON，订阅响应 `delivery=webpush`

#### Scenario: 端点失效

- **WHEN** 推送服务返回 404 或 410
- **THEN** 该端点从 `push_endpoints` 自动删除，其他端点不受影响

#### Scenario: 临时失败

- **WHEN** 推送返回 5xx/网络错误
- **THEN** 保留端点并记录日志，通知本身仍已落库

#### Scenario: 未配置 VAPID

- **WHEN** 私钥为空
- **THEN** 订阅仍可保存，但响应 `delivery=demo`，不发起网络请求

#### Scenario: 密钥校验

- **WHEN** 启用投递但订阅缺少 p256dh/auth
- **THEN** 返回 400 `VALIDATION_ERROR`

#### Scenario: 提交后投递

- **WHEN** 通知事务回滚
- **THEN** 不发送推送，避免幽灵提醒

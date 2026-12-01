# Spec Delta

## ADDED Requirements

### Requirement: 成员超时

管理员 SHALL 能对成员设置 1 分钟–7 天的超时并解除；超时期间成员 MUST 无法发送消息或添加回应。

#### Scenario: 设置超时

- **WHEN** 管理员对成员设置 10 分钟禁言
- **THEN** 成员记录 `timeout_until`，审计写入，成员列表显示已禁言

#### Scenario: 禁止发言

- **WHEN** 被禁言成员发送频道消息
- **THEN** 返回 403，field=`timeout`，消息不落库

#### Scenario: 禁止回应

- **WHEN** 被禁言成员添加消息回应
- **THEN** 返回 403，不创建回应

#### Scenario: 解除

- **WHEN** 管理员将 minutes 设为 null 或 0
- **THEN** 清除超时，成员恢复发言

#### Scenario: 权限与层级

- **WHEN** 操作者无 KICK_MEMBERS 或目标角色不低于自己
- **THEN** 返回 403

#### Scenario: 自动过期

- **WHEN** 超过 `timeout_until`
- **THEN** 发言限制与列表状态自动失效，无需后台任务

#### Scenario: 客户端菜单

- **WHEN** 右键成员
- **THEN** 可选择 10 分钟/1 小时/1 天禁言或解除

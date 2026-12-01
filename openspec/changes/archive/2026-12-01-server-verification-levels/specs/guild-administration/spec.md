# Spec Delta

## ADDED Requirements

### Requirement: 服务器验证等级

服务器 SHALL 支持 0–3 级发言验证；不满足条件的成员发送消息 MUST 被拒绝并说明原因。

#### Scenario: 邮箱验证

- **WHEN** 等级为 1 且成员邮箱未验证
- **THEN** 发送消息返回 403，验证邮箱后可发送

#### Scenario: 账号时长

- **WHEN** 等级为 2 或 3 且账号注册不足 5/10 分钟
- **THEN** 返回 403，达到时长后可发送

#### Scenario: 默认不限制

- **WHEN** 等级为 0
- **THEN** 所有有 SEND_MESSAGES 的成员正常发送

#### Scenario: 配置权限

- **WHEN** 管理员修改验证等级
- **THEN** 需要 MANAGE_SERVER，立即保存并广播服务器更新

#### Scenario: 客户端选择

- **WHEN** 管理员打开服务器概览
- **THEN** 可切换无/低/中/高，当前值高亮；失败回滚

# Spec Delta

## ADDED Requirements

### Requirement: 拒绝理由与冷却

服务端 SHALL 支持拒绝理由并对再申请施加冷却。

#### Scenario: 拒绝附带原因

- **WHEN** 管理员拒绝申请并填写理由
- **THEN** 记录拒绝理由并在通知中附带

#### Scenario: 冷却拦截

- **WHEN** 被拒用户在 24 小时内从发现页或邀请再次申请
- **THEN** 返回 403 并提示约需等待小时数

#### Scenario: 冷却结束

- **WHEN** 超过 24 小时后再次申请
- **THEN** 复用原记录重置为 pending

#### Scenario: 通过

- **WHEN** 管理员通过申请
- **THEN** 记录决策时间并清空拒绝理由

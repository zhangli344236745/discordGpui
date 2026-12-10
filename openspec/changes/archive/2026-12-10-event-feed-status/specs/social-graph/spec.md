# Spec Delta

## ADDED Requirements

### Requirement: 活动订阅状态

服务器 SHALL 提供活动订阅状态查询。

#### Scenario: 未开启

- **WHEN** 管理员查询且未生成订阅
- **THEN** 返回 `enabled=false` 与空时间

#### Scenario: 已开启

- **WHEN** 管理员已生成订阅
- **THEN** 返回 `enabled=true` 与生成时间

#### Scenario: 撤销

- **WHEN** 管理员撤销订阅
- **THEN** 状态恢复为未开启

#### Scenario: 权限

- **WHEN** 非管理员查询状态
- **THEN** 返回 403

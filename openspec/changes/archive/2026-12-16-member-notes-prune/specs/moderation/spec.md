# Spec Delta

## ADDED Requirements

### Requirement: 清理旧审核备注

服务端 SHALL 支持按天数清理审核备注。

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 调用清理
- **THEN** 返回 403

#### Scenario: 清理

- **WHEN** 指定天数并执行清理
- **THEN** 删除早于该天数的备注并返回数量

#### Scenario: 保留近期

- **WHEN** 备注在时间范围内
- **THEN** 不被删除

#### Scenario: 非法天数

- **WHEN** 天数小于 1 或大于 3650
- **THEN** 返回 422

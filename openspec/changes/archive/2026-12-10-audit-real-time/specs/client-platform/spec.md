# Spec Delta

## ADDED Requirements

### Requirement: 审计真实时间

客户端 SHALL 使用服务端创建时间展示审计日志。

#### Scenario: 在线日志

- **WHEN** 审计条目包含创建时间
- **THEN** 显示 `MM-DD HH:MM`

#### Scenario: 本地演示

- **WHEN** 条目没有创建时间
- **THEN** 回退序号相对时间

#### Scenario: 导出

- **WHEN** 导出审计 CSV
- **THEN** 包含时间列

#### Scenario: 时区原样

- **WHEN** 服务端返回 ISO 时间
- **THEN** 客户端不做时区换算，直接截取展示

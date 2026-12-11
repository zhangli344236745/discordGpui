# Spec Delta

## ADDED Requirements

### Requirement: 审计相对时间

审计接口 SHALL 返回条目相对当前时间的分钟数。

#### Scenario: 新日志

- **WHEN** 审计条目刚创建
- **THEN** `minutes_ago` 为 0

#### Scenario: 旧日志

- **WHEN** 条目创建较早
- **THEN** 返回对应分钟数

#### Scenario: 时钟偏差

- **WHEN** 创建时间晚于当前时间
- **THEN** 分钟数归 0

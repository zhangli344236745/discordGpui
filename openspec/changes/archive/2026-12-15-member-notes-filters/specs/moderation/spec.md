# Spec Delta

## ADDED Requirements

### Requirement: 审核备注过滤

服务端 SHALL 支持按作者与时间过滤审核备注。

#### Scenario: 作者

- **WHEN** 指定 `author_id`
- **THEN** 只返回该作者的备注

#### Scenario: 时间

- **WHEN** 指定 `days`
- **THEN** 只返回该时间范围内的备注

#### Scenario: 组合

- **WHEN** 同时指定作者与时间
- **THEN** 两个条件同时生效

#### Scenario: 非法时间

- **WHEN** `days` 为 0 或超过 3650
- **THEN** 返回 422

#### Scenario: 导出

- **WHEN** 导出时带过滤参数
- **THEN** CSV 只包含匹配记录

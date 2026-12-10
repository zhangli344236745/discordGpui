# Spec Delta

## ADDED Requirements

### Requirement: 成员增长来源钻取

管理员 SHALL 能按加入来源筛选成员增长统计。

#### Scenario: 按来源筛选

- **WHEN** 请求带有 `source`
- **THEN** 只统计该来源的加入事件

#### Scenario: 每日趋势

- **WHEN** 指定来源
- **THEN** 每日趋势只含该来源的加入

#### Scenario: 离开

- **WHEN** 指定来源
- **THEN** 离开数为 0

#### Scenario: 来源列表

- **WHEN** 指定来源
- **THEN** 来源列表只含该来源及数量

#### Scenario: 空匹配

- **WHEN** 来源没有匹配事件
- **THEN** 返回 0 与空列表

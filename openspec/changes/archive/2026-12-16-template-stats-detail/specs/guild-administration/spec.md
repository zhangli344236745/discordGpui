# Spec Delta

## ADDED Requirements

### Requirement: 模板统计明细

服务端 SHALL 在模板统计中返回类型分布与 Top 使用者。

#### Scenario: 类型分布

- **WHEN** 请求模板统计
- **THEN** `by_kind` 包含 create 与 apply 次数

#### Scenario: Top 使用者

- **WHEN** 多个用户使用过模板
- **THEN** `top_users` 按次数降序最多返回 5 位

#### Scenario: 最近使用

- **WHEN** 模板被使用
- **THEN** `last_used_at` 为最近一次使用时间

#### Scenario: 无模板

- **WHEN** 服务器没有保存模板
- **THEN** 返回全 0 且空列表

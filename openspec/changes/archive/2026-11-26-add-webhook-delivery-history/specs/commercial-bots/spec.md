# Spec Delta

## ADDED Requirements

### Requirement: Webhook 最近投递历史

Webhook 列表 SHALL 返回每个 Webhook 最近最多 5 条投递消息的摘要与时间，供管理页快速确认连续推送是否到达。

#### Scenario: 展示最近五条

- **WHEN** Webhook 已投递 6 条消息
- **THEN** `recent_deliveries` 返回最新 5 条，按时间从新到旧

#### Scenario: 不足五条

- **WHEN** Webhook 只投递过 2 条
- **THEN** 返回这 2 条，管理页显示两行

#### Scenario: 已删除消息

- **WHEN** 某条历史投递被删除
- **THEN** 该条不出现，列表自动由更早的一条补齐（仍最多 5 条）

#### Scenario: 摘要格式

- **WHEN** 投递内容含换行或超过 80 字
- **THEN** 列表内容去换行并截断为 80 字，界面单行省略

# Spec Delta

## ADDED Requirements

### Requirement: 成员加入元数据

成员列表 SHALL 返回加入顺序与加入时长。

#### Scenario: 加入顺序

- **WHEN** 请求成员列表
- **THEN** 每位成员包含按 joined_at 升序计算的 `joined_rank`

#### Scenario: 加入分钟

- **WHEN** 请求成员列表
- **THEN** 每位成员包含加入至今的分钟数

#### Scenario: 新加入

- **WHEN** 成员刚加入
- **THEN** `joined_minutes` 为 0 且 `joined_rank` 最大

#### Scenario: 负值

- **WHEN** 服务器时间与成员时间存在偏差
- **THEN** 分钟数不小于 0

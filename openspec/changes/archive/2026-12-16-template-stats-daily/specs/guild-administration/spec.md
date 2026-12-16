# Spec Delta

## ADDED Requirements

### Requirement: 模板每日使用趋势

服务端 SHALL 在模板统计中返回最近 14 天每日使用次数。

#### Scenario: 固定长度

- **WHEN** 请求模板统计
- **THEN** `daily` 固定包含最近 14 天（含今天）升序日期

#### Scenario: 缺失补零

- **WHEN** 某天没有使用
- **THEN** 该天 count 为 0

#### Scenario: 统计当天

- **WHEN** 今天有使用
- **THEN** 今天对应项 count 等于当天使用次数

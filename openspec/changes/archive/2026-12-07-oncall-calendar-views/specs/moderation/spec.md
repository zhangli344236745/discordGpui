# Spec Delta

## ADDED Requirements

### Requirement: 值班日历周/月视图

值班日历 SHALL 支持周与月视图。

#### Scenario: 月视图

- **WHEN** 请求 `GET /servers/{id}/oncall/calendar?days=30`
- **THEN** 返回从今天起 30 个日期，每天都含日期、星期与轮班

#### Scenario: 周视图

- **WHEN** 请求 `days=7`
- **THEN** 返回 7 个日期

#### Scenario: 跨天轮班

- **WHEN** 轮班覆盖多天
- **THEN** 该轮班出现在覆盖的每个日期下

#### Scenario: 空日期

- **WHEN** 某天没有轮班
- **THEN** 返回该日期且轮班数组为空

#### Scenario: 客户端切换

- **WHEN** 用户点击列表/周/月
- **THEN** 按所选视图渲染，当前班次高亮

#### Scenario: 参数范围

- **WHEN** `days` 小于 7 或大于 31
- **THEN** 返回 422

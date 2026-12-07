# Spec Delta

## ADDED Requirements

### Requirement: 值班日历视图

值班轮班 SHALL 支持按时间窗查看并标记当前班次。

#### Scenario: 时间窗过滤

- **WHEN** 请求 `GET /servers/{id}/oncall/shifts?days=30`
- **THEN** 只返回与未来 30 天有交集的轮班，按开始时间升序

#### Scenario: 当前班次

- **WHEN** 当前时间落在某轮班区间
- **THEN** 该轮班返回 `active=true`

#### Scenario: 超出时间窗

- **WHEN** 轮班开始时间晚于时间窗
- **THEN** 不出现在结果中

#### Scenario: 客户端分组

- **WHEN** 值班卡片渲染轮班
- **THEN** 按日期分组显示时间、成员、备注与当前标记

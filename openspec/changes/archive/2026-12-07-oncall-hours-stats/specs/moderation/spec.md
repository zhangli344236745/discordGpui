# Spec Delta

## ADDED Requirements

### Requirement: 值班时长统计

值班页面 SHALL 按成员统计窗口内实际值班时长。

#### Scenario: 历史班次

- **WHEN** 某成员在窗口内有已结束轮班
- **THEN** 其完整时长计入统计

#### Scenario: 当前班次

- **WHEN** 某成员正在值班
- **THEN** 只统计从开始到当前的时间，并标记为当前

#### Scenario: 排序

- **WHEN** 返回多人统计
- **THEN** 按分钟数从高到低排序

#### Scenario: 时间窗

- **WHEN** 选择 7/30/90 天
- **THEN** 只统计窗口内的重叠时长

#### Scenario: 无记录

- **WHEN** 窗口内没有轮班
- **THEN** 返回空数组与总时长 0

#### Scenario: 当前人

- **WHEN** 当前时间命中某轮班
- **THEN** `current_user_id` 返回该成员

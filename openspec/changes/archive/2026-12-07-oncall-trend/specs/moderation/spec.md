# Spec Delta

## ADDED Requirements

### Requirement: 值班时长趋势

值班统计 SHALL 提供每日值班时长趋势。

#### Scenario: 每日聚合

- **WHEN** 请求 `days=30`
- **THEN** 返回 30 个日期及每日分钟数、班次数

#### Scenario: 跨午夜拆分

- **WHEN** 轮班跨越午夜
- **THEN** 两天的分钟数按实际重叠拆分

#### Scenario: 今天截断

- **WHEN** 今天尚未结束
- **THEN** 今天只统计到当前时间

#### Scenario: 无值班日

- **WHEN** 某天没有轮班
- **THEN** 返回该日期且分钟为 0

#### Scenario: 客户端趋势图

- **WHEN** 统计卡片渲染趋势
- **THEN** 按每日分钟显示归一化柱状图

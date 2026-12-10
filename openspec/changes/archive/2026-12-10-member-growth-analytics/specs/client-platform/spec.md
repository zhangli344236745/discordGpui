# Spec Delta

## ADDED Requirements

### Requirement: 成员增长卡片

客户端 SHALL 在服务器设置「增长」页展示成员增长。

#### Scenario: 指标

- **WHEN** 卡片加载完成
- **THEN** 显示加入、离开与净增

#### Scenario: 趋势

- **WHEN** 有每日数据
- **THEN** 显示最近每日加入柱状

#### Scenario: 来源

- **WHEN** 有加入来源
- **THEN** 显示来源与数量 Top 5

#### Scenario: 空状态

- **WHEN** 没有成员变动
- **THEN** 显示「暂无成员变动记录。」

#### Scenario: 日期切换

- **WHEN** 切换 7/30/90 天
- **THEN** 重新拉取统计

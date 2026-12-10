# Spec Delta

## ADDED Requirements

### Requirement: 活动提醒投递

服务端 SHALL 在活动开始前为已报名成员投递提醒通知。

#### Scenario: 到期投递

- **WHEN** 当前时间达到 `starts_at - reminder_minutes`
- **THEN** 为报名成员创建一条活动提醒通知

#### Scenario: 幂等

- **WHEN** 同一报名已投递
- **THEN** 后续扫描不再重复通知

#### Scenario: 时间变更

- **WHEN** 活动开始时间被修改
- **THEN** 清空该活动的已投递标记，按新时间重新提醒

#### Scenario: 活动已结束

- **WHEN** 扫描到已结束的活动
- **THEN** 只标记不再投递，不产生通知

#### Scenario: 通知跳转

- **WHEN** 活动绑定频道
- **THEN** 通知目标为该频道；未绑定则使用服务器第一个频道

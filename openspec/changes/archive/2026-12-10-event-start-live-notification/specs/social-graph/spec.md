# Spec Delta

## ADDED Requirements

### Requirement: 活动开始通知

服务端 SHALL 在活动开始时为已报名成员投递一次开始通知。

#### Scenario: 开始投递

- **WHEN** 活动开始且仍未结束
- **THEN** 为每位已报名成员创建一条「活动已开始」通知

#### Scenario: 幂等

- **WHEN** 同一报名已收到开始通知
- **THEN** 后续扫描不再重复投递

#### Scenario: 不提醒报名

- **WHEN** 成员选择了开始前不提醒
- **THEN** 活动开始时仍会收到开始通知

#### Scenario: 时间变更

- **WHEN** 活动开始时间被修改
- **THEN** 清空开始通知标记，按新时间重新投递

#### Scenario: 已结束

- **WHEN** 扫描到早已结束的活动
- **THEN** 只标记不再通知

#### Scenario: 跳转

- **WHEN** 活动绑定频道
- **THEN** 通知目标为该频道；未绑定则使用服务器第一个频道

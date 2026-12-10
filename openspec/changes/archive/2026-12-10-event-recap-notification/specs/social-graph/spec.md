# Spec Delta

## ADDED Requirements

### Requirement: 活动结束回顾

服务端 SHALL 在活动结束后为报名成员投递一次回顾通知。

#### Scenario: 已结束

- **WHEN** 活动时长结束且仍有报名记录
- **THEN** 为每位报名成员创建一条回顾通知

#### Scenario: 回顾内容

- **WHEN** 投递回顾
- **THEN** 正文包含报名人数与签到人数

#### Scenario: 幂等

- **WHEN** 同一报名已收到回顾
- **THEN** 后续扫描不再重复投递

#### Scenario: 未结束

- **WHEN** 活动仍在进行
- **THEN** 不投递回顾

#### Scenario: 时间变更

- **WHEN** 活动开始时间被修改
- **THEN** 清空回顾标记，按新结束时间重新投递

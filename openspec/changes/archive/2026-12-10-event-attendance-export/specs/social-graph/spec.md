# Spec Delta

## ADDED Requirements

### Requirement: 活动出席明细

活动报名列表 SHALL 返回签到状态。

#### Scenario: 已签到

- **WHEN** 管理员或成员拉取活动报名列表
- **THEN** 每位报名成员包含 `checked_in` 与 `checked_in_at`

#### Scenario: 未签到

- **WHEN** 报名成员尚未签到
- **THEN** `checked_in` 为 false，签到时间为 null

#### Scenario: 取消报名

- **WHEN** 成员取消报名
- **THEN** 该成员不再出现在报名列表

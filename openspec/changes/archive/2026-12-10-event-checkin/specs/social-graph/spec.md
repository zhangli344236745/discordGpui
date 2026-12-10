# Spec Delta

## ADDED Requirements

### Requirement: 活动签到

已报名成员 SHALL 能对活动签到并统计出席人数。

#### Scenario: 签到

- **WHEN** 已报名成员请求签到
- **THEN** 记录签到时间并返回签到状态与人数

#### Scenario: 重复签到

- **WHEN** 已签到成员再次签到
- **THEN** 保持已签到且人数不重复增加

#### Scenario: 取消签到

- **WHEN** 成员取消签到
- **THEN** 清除签到时间并减少签到人数

#### Scenario: 未报名

- **WHEN** 未报名成员请求签到
- **THEN** 返回 400

#### Scenario: 取消报名

- **WHEN** 已签到成员取消报名
- **THEN** 签到记录随报名行删除

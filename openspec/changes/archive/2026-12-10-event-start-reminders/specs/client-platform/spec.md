# Spec Delta

## ADDED Requirements

### Requirement: 活动开始提醒

客户端 SHALL 允许已报名成员选择活动开始前的提醒时间。

#### Scenario: 设置提醒

- **WHEN** 成员已报名且活动尚未开始
- **THEN** 卡片显示提前 15 分钟、提前 1 小时与不提醒三个档位

#### Scenario: 修改提醒

- **WHEN** 成员切换提醒档位
- **THEN** 服务端更新报名记录并允许重新计算投递

#### Scenario: 不提醒

- **WHEN** 成员选择不提醒
- **THEN** 该报名不再产生活动提醒

#### Scenario: 取消报名

- **WHEN** 成员取消报名
- **THEN** 提醒设置与已投递标记一并删除

#### Scenario: 离线回退

- **WHEN** 客户端处于离线演示
- **THEN** 本地活动卡片仍可切换提醒档位

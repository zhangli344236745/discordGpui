# Spec Delta

## ADDED Requirements

### Requirement: 活动签到入口

客户端 SHALL 在进行中的已报名活动上提供签到入口。

#### Scenario: 进行中

- **WHEN** 活动进行中且当前用户已报名
- **THEN** 卡片显示签到或已签到按钮

#### Scenario: 出席统计

- **WHEN** 卡片展示活动
- **THEN** 显示签到人数

#### Scenario: 离线回退

- **WHEN** 客户端处于离线演示
- **THEN** 本地切换签到状态并更新人数

# Spec Delta

## ADDED Requirements

### Requirement: 活动个人筛选

客户端 SHALL 支持按报名与签到状态筛选活动。

#### Scenario: 我报名的

- **WHEN** 用户选择「我报名的」
- **THEN** 只显示当前用户已报名的活动

#### Scenario: 我签到的

- **WHEN** 用户选择「我签到的」
- **THEN** 只显示当前用户已签到的活动

#### Scenario: 计数

- **WHEN** 活动面板显示筛选
- **THEN** 每个筛选显示实时数量

#### Scenario: 英文界面

- **WHEN** 语言为英文
- **THEN** 筛选标签显示英文

#### Scenario: 离线

- **WHEN** 客户端使用离线演示数据
- **THEN** 个人筛选同样生效

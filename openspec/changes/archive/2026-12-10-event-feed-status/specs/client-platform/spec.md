# Spec Delta

## ADDED Requirements

### Requirement: 活动订阅状态展示

客户端 SHALL 在活动面板展示订阅状态。

#### Scenario: 已开启

- **WHEN** 活动面板打开且订阅有效
- **THEN** 显示「订阅已开启 · 日期」Chip

#### Scenario: 生成后

- **WHEN** 生成订阅成功
- **THEN** 状态与日期刷新

#### Scenario: 撤销后

- **WHEN** 撤销订阅成功
- **THEN** 状态 Chip 消失

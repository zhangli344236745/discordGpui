# Spec Delta

## ADDED Requirements

### Requirement: 活动出席 CSV 导出

客户端 SHALL 允许导出活动报名与签到明细。

#### Scenario: 导出入口

- **WHEN** 查看非离线演示活动
- **THEN** 卡片显示出席明细导出按钮

#### Scenario: 导出内容

- **WHEN** 用户选择保存位置
- **THEN** 生成含用户、签到状态、签到时间与报名时间的 CSV

#### Scenario: 字段转义

- **WHEN** 显示名包含逗号、引号或换行
- **THEN** 按 CSV 规则转义

#### Scenario: 离线演示

- **WHEN** 活动属于离线演示数据
- **THEN** 不显示导出入口并提示没有出席明细

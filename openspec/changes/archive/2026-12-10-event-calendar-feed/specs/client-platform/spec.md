# Spec Delta

## ADDED Requirements

### Requirement: 活动订阅入口

客户端 SHALL 在活动面板提供日历订阅入口。

#### Scenario: 生成并复制

- **WHEN** 用户点击「订阅日历」
- **THEN** 客户端生成链接、复制到剪贴板并显示提示

#### Scenario: 离线

- **WHEN** 客户端处于离线模式
- **THEN** 提示无法生成订阅链接

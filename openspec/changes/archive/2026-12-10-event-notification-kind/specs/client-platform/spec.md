# Spec Delta

## ADDED Requirements

### Requirement: 活动通知筛选

客户端 SHALL 在收件箱单独展示和筛选活动通知。

#### Scenario: 类型

- **WHEN** 收到 `event` 通知
- **THEN** 显示日历图标与「活动」标签

#### Scenario: 筛选

- **WHEN** 用户选择「活动」筛选
- **THEN** 只显示活动通知

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 活动与其它通知类型标签显示英文

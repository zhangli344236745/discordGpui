# Spec Delta

## ADDED Requirements

### Requirement: 活动通知类型

活动提醒、开始与回顾通知 SHALL 使用独立通知类型。

#### Scenario: 提醒

- **WHEN** 活动开始前提醒投递
- **THEN** 通知 kind 为 `event`

#### Scenario: 开始

- **WHEN** 活动开始通知投递
- **THEN** 通知 kind 为 `event`

#### Scenario: 回顾

- **WHEN** 活动回顾投递
- **THEN** 通知 kind 为 `event`

#### Scenario: 兼容

- **WHEN** 客户端收到旧 `reminder` 通知
- **THEN** 仍按消息提醒展示

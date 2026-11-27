# Spec Delta

## ADDED Requirements

### Requirement: 私信回执实时刷新

私信一方已读位置变化时，系统 SHALL 向双方广播 `DM_READ_RECEIPT`，客户端 SHALL 在当前私信收到对方事件时刷新读者列表。

#### Scenario: 对方阅读私信

- **WHEN** 对方在当前私信标记已读
- **THEN** 客户端收到 `DM_READ_RECEIPT` 并更新自己的消息回执

#### Scenario: 其它私信

- **WHEN** 收到非当前私信的已读事件
- **THEN** 不刷新当前会话

#### Scenario: 自己事件

- **WHEN** 事件 user_id 是自己
- **THEN** 忽略

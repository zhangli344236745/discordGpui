# Spec Delta

## ADDED Requirements

### Requirement: 频道回执实时刷新

频道已读位置变化时，系统 SHALL 向同服务器成员广播 `READ_RECEIPT`，客户端 SHALL 在当前频道收到他人事件时刷新读者列表。

#### Scenario: 他人阅读当前频道

- **WHEN** 成员 B 在频道 A 标记已读
- **THEN** 正在查看 A 的其他成员收到 `READ_RECEIPT` 并刷新回执

#### Scenario: 非当前频道

- **WHEN** 客户端收到其它频道的 `READ_RECEIPT`
- **THEN** 不发起刷新请求

#### Scenario: 自己已读

- **WHEN** 事件 user_id 等于自己
- **THEN** 忽略，避免重复刷新

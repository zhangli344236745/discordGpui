# Spec Delta

## ADDED Requirements

### Requirement: 通知单条移除

客户端 SHALL 允许在通知中心逐条移除通知。

#### Scenario: 移除单条通知

- **WHEN** 用户点击某条通知右侧的「移除」
- **THEN** 只隐藏该条本地通知，其余通知保持不变，未读数量随隐藏同步减少

#### Scenario: 重复移除

- **WHEN** 同一通知 key 已被移除
- **THEN** 不会重复加入已移除集合

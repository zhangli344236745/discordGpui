# Spec Delta

## ADDED Requirements

### Requirement: 私信已读回执

私信会话 SHALL 返回双方最后已读消息与展示信息，供客户端为本人消息显示真实读者。

#### Scenario: 对方已读

- **WHEN** 对方最后已读位置晚于或等于本人某条私信
- **THEN** 该消息显示「已读 1 人」，点开显示对方名字与时间

#### Scenario: 未读

- **WHEN** 对方最后已读位置早于本人最新消息
- **THEN** 最新消息保持「已送达」

#### Scenario: 刷新

- **WHEN** 用户打开或重新进入私信会话
- **THEN** 客户端拉取 read-states 并更新消息回执

#### Scenario: 非参与者

- **WHEN** 调用者不是该私信成员
- **THEN** 返回 404，不返回任何已读信息

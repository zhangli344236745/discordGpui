# Spec Delta

## ADDED Requirements

### Requirement: 群通话邀请状态

系统 SHALL 为群通话记录每位成员的邀请状态：`pending`、`accepted`、`declined`、`timeout`；仅 pending 可被首次响应。

#### Scenario: 发起通话

- **WHEN** 成员发起群通话
- **THEN** 为其他群成员创建 pending 邀请，通话响应包含 `invites`

#### Scenario: 加入

- **WHEN** 被邀请成员加入通话
- **THEN** 其邀请状态置为 accepted 并成为参与者

#### Scenario: 拒绝

- **WHEN** 被邀请成员忽略邀请
- **THEN** 状态置为 declined，广播 `GROUP_CALL_UPDATE`

#### Scenario: 超时

- **WHEN** 邀请 45 秒未响应
- **THEN** 客户端提交 timeout，状态置为 timeout

#### Scenario: 已响应不覆盖

- **WHEN** 已 accepted 的成员再次提交拒绝
- **THEN** 状态保持 accepted，通话与参与者不变

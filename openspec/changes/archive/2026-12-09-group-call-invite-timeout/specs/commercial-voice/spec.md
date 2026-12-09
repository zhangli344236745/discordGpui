# Spec Delta

## ADDED Requirements

### Requirement: 群组邀请超时

系统 SHALL 在群组通话邀请超时后标记状态并通知被邀请人。

#### Scenario: 邀请超时

- **WHEN** 被邀请人超过时限未响应
- **THEN** 邀请状态变为 timeout

#### Scenario: 未接通知

- **WHEN** 邀请超时
- **THEN** 被邀请人收到「未接群组通话」通知

#### Scenario: 通知内容

- **WHEN** 客户端读取通知
- **THEN** 正文包含群组名、发起人与语音/视频类型

#### Scenario: 实时目标

- **WHEN** 用户点击通知
- **THEN** 打开对应群组会话

#### Scenario: 幂等

- **WHEN** watchdog 重复扫描
- **THEN** 已超时邀请不再重复通知

#### Scenario: 可配置

- **WHEN** 设置 GROUP_CALL_INVITE_TIMEOUT_SECONDS
- **THEN** 超时判定使用该值

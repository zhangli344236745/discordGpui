# Spec Delta

## ADDED Requirements

### Requirement: 未知会话消息缓冲

私信消息先于 `DM_CREATE` 到达时，客户端 SHALL 缓冲该消息并在会话结构刷新后补入，
MUST NOT 静默丢弃。

#### Scenario: 新会话首条消息

- **WHEN** 收到某 `dm_id` 的消息但本地尚无该会话映射
- **THEN** 消息进入缓冲；结构刷新后出现在对应私信列表并计入未读

#### Scenario: 缓冲上限

- **WHEN** 未知会话消息超过 50 条仍未建立映射
- **THEN** 后续消息丢弃，已缓冲的不重复

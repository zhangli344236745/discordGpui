# Spec Delta

## ADDED Requirements

### Requirement: 私信消息转发

私信会话 SHALL 支持把频道或私信消息转发进来，并把私信消息转发出去；转发来源必须可追溯并遵守屏蔽关系。

#### Scenario: 转发到私信

- **WHEN** 用户选择某条私信作为转发目标
- **THEN** 消息写入该 DM，双方收到 `MESSAGE_CREATE`，发送者已读位置前进

#### Scenario: 从私信转发

- **WHEN** 用户转发一条 DM 消息到频道
- **THEN** 目标消息的 `forward_from` 标记 `is_dm=true` 与好友名，客户端显示「转发自 @好友」

#### Scenario: 屏蔽

- **WHEN** 目标私信对端已屏蔽发送者
- **THEN** 返回 403 `DIRECT_MESSAGE`，不写入消息

#### Scenario: 非参与者

- **WHEN** 调用者不是来源 DM 或目标 DM 的参与者
- **THEN** 返回 404，不泄露会话内容

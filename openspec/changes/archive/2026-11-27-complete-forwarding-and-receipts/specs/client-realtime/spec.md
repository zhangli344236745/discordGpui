# Spec Delta

## ADDED Requirements

### Requirement: 真实消息转发

客户端 SHALL 在登录状态下通过服务端转发消息到频道或私信，并展示来源；离线模式 MAY 保留本地演示行为。

#### Scenario: 频道转发到频道

- **WHEN** 用户把频道消息转发到另一个频道
- **THEN** 目标频道收到 `type=forward` 的消息，正文上方显示「转发自 #原频道」

#### Scenario: 频道转发到私信

- **WHEN** 用户把频道消息转发到好友私信
- **THEN** 双方收到该私信消息，`payload.forward_from.is_dm=false`，来源标签可点击跳回频道

#### Scenario: 私信转发到频道

- **WHEN** 用户在私信中转发一条消息到频道
- **THEN** 频道消息来源显示「转发自 @好友」，点击可打开对应私信

#### Scenario: 离线

- **WHEN** 后端不可达
- **THEN** 保留本地插入的转发消息并提示已转发到目标

#### Scenario: 权限

- **WHEN** 用户对目标频道没有 SEND_MESSAGES 或不是私信参与者
- **THEN** 分别返回 403/404，不产生消息

### Requirement: 频道已读回执

客户端 SHALL 使用 `/channels/{id}/read-states` 为本人消息展示真实读者。

#### Scenario: 有人读到

- **WHEN** 成员 B 的最后已读位置晚于或等于本人某条消息
- **THEN** 该消息显示「已读 1 人」，点开显示 B 的名字与时间

#### Scenario: 无人读到

- **WHEN** 没有任何成员读到该消息
- **THEN** 状态保持「已送达」，不显示已读详情

#### Scenario: 刷新

- **WHEN** 用户打开频道或消息加载完成
- **THEN** 客户端重新拉取已读位置并更新自己的消息

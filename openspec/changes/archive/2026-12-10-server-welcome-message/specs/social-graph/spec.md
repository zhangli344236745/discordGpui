# Spec Delta

## ADDED Requirements

### Requirement: 入群欢迎消息

服务器 SHALL 在配置频道为新成员发送系统欢迎消息。

#### Scenario: 邀请加入

- **WHEN** 成员通过邀请加入且配置了欢迎频道
- **THEN** 频道新增一条含成员名与服务器名的系统消息

#### Scenario: 发现页加入

- **WHEN** 成员通过发现页加入
- **THEN** 同样发送欢迎消息

#### Scenario: 关闭

- **WHEN** 欢迎频道为 None
- **THEN** 不发送欢迎消息

#### Scenario: 非法频道

- **WHEN** 配置的频道不属于服务器或不是文字频道
- **THEN** PATCH 返回 404

#### Scenario: 实时

- **WHEN** 欢迎消息写入
- **THEN** 通过 MESSAGE_CREATE 推送到服务器

#### Scenario: 机器人作者

- **WHEN** 客户端渲染欢迎消息
- **THEN** 作者显示为系统机器人

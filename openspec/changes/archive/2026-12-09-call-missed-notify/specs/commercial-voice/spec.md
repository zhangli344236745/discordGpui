# Spec Delta

## ADDED Requirements

### Requirement: 未接来电通知

系统 SHALL 在私信呼叫超时后给被叫方写入未接来电通知。

#### Scenario: 超时通知

- **WHEN** 呼叫超时未接听
- **THEN** 被叫方收到「未接来电」通知

#### Scenario: 通知内容

- **WHEN** 客户端读取通知
- **THEN** 标题为未接来电，正文包含主叫与语音/视频类型

#### Scenario: 实时推送

- **WHEN** 通知写入
- **THEN** 通过 NOTIFICATION_CREATE 推送给被叫方

#### Scenario: 无重复

- **WHEN** 同一呼叫已经超时结束
- **THEN** 不再重复写入通知

### Requirement: 摘要参与者交互

系统 SHALL 允许从通话摘要卡片打开参与者资料。

#### Scenario: 点击参与者

- **WHEN** 用户点击摘要卡片中的参与者名称
- **THEN** 打开该用户资料卡

#### Scenario: 多参与者

- **WHEN** 参与者较多
- **THEN** 名称自动换行展示，不丢失成员

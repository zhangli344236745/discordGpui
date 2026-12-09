# Spec Delta

## ADDED Requirements

### Requirement: 通话摘要消息

系统 SHALL 在通话结束后向对应会话写入可操作的通话摘要卡片。

#### Scenario: 私信通话结束

- **WHEN** 私信通话挂断或拒接
- **THEN** 会话中写入一条 `type=call` 消息，包含结果与时长

#### Scenario: 群组通话结束

- **WHEN** 群组通话被结束或最后一人离开
- **THEN** 群组会话中写入通话摘要，包含参与者

#### Scenario: 幂等

- **WHEN** 同一通话重复挂断或重复结束
- **THEN** 只生成一条摘要消息

#### Scenario: 卡片展示

- **WHEN** 客户端加载通话摘要
- **THEN** 显示语音/视频图标、结果、时长、参与者与「回拨」

#### Scenario: 回拨私信

- **WHEN** 用户点击私信通话卡片的「回拨」
- **THEN** 对当前私信发起同类型通话

#### Scenario: 回拨群组

- **WHEN** 用户点击群组通话卡片的「回拨」
- **THEN** 加入现有群组通话或发起新的同类型通话

#### Scenario: 旧数据

- **WHEN** 消息没有 call payload 或旧快照缺字段
- **THEN** 按普通消息处理，不影响加载

# Spec Delta

## ADDED Requirements

### Requirement: 被动静音同步

管理员在频道语音静音某参与者时，被静音客户端 MUST 关闭本地麦克风并停止采集；取消静音 MUST NOT 自动重新开麦。

#### Scenario: 被管理员静音

- **WHEN** 客户端收到 `VOICE_STATE_UPDATE`，自己的 `mic=false`
- **THEN** 本地麦克风状态置为关闭并向引擎发送 `SetMic(false)`

#### Scenario: 已闭麦重复事件

- **WHEN** 本地已经闭麦且再次收到自己的 `mic=false`
- **THEN** 不重复发送引擎指令

#### Scenario: 取消静音

- **WHEN** 管理员取消静音，事件中自己的 `mic=true`
- **THEN** 客户端保持本地状态，不自动开麦

# Spec Delta

## ADDED Requirements

### Requirement: Stage 音频控制

Stage SHALL 根据席位同步麦克风状态。

#### Scenario: 加入听众

- **WHEN** 用户加入 Stage 听众
- **THEN** 服务端将该用户音频轨静音

#### Scenario: 晋升发言者

- **WHEN** 主持人把听众提升为发言者
- **THEN** 服务端解除其音频轨静音，客户端自动打开麦克风

#### Scenario: 降为听众

- **WHEN** 发言者被降为听众
- **THEN** 服务端重新静音，客户端关闭麦克风

#### Scenario: 麦克风控制

- **WHEN** 发言者点击麦克风按钮
- **THEN** 本地采集与服务端状态同步切换

#### Scenario: 结束 Stage

- **WHEN** 主持人结束 Stage
- **THEN** 在房间内的客户端自动退出语音

#### Scenario: 静音失败

- **WHEN** LiveKit RoomService 不可用
- **THEN** 席位变更仍然成功，只记录日志

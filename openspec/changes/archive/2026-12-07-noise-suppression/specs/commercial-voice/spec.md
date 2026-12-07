# Spec Delta

## ADDED Requirements

### Requirement: 噪音抑制

语音频道 SHALL 允许开关软件噪音抑制。

#### Scenario: 默认开启

- **WHEN** 用户首次加入语音
- **THEN** 噪音抑制按默认开启下发给音频引擎

#### Scenario: 关闭降噪

- **WHEN** 用户关闭噪音抑制
- **THEN** 音频处理配置立即更新

#### Scenario: 重新开启

- **WHEN** 用户再次开启
- **THEN** 音频处理恢复降噪

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 降噪偏好保持

#### Scenario: 引擎失败

- **WHEN** 音频处理配置失败
- **THEN** 通话继续，只记录日志

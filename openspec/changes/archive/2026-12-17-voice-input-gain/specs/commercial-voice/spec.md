# Spec Delta

## ADDED Requirements

### Requirement: 输入音量与本地预览音量

客户端 SHALL 将输入音量应用于语音消息录制，并将输出音量应用于麦克风测试与语音消息预览回放。

#### Scenario: 语音消息录制输入音量

- **WHEN** 用户以 0–100 的输入音量录制并发送语音消息
- **THEN** 录制的 ffmpeg 滤镜或原生 WAV 转 Ogg 过程按输入音量增益输出

#### Scenario: 原生与回退一致

- **WHEN** 使用原生 WAV 采集或 ffmpeg 采集
- **THEN** 两种路径都会应用输入音量，默认 100% 不改变电平

#### Scenario: 本地预览回放音量

- **WHEN** 播放麦克风测试回放或语音消息发送前预览
- **THEN** 使用当前输出音量播放

#### Scenario: 旧偏好兼容

- **WHEN** 偏好未包含音量字段
- **THEN** 默认输入 80%、输出 100%

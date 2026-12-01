# Spec Delta

## ADDED Requirements

### Requirement: 语音消息

用户 SHALL 能录制、发送与播放语音消息；频道、群组与私信 MUST 支持语音消息类型与单音频附件。

#### Scenario: 录制发送

- **WHEN** 用户点击麦克风录制后再次点击停止
- **THEN** 上传音频并发送语音消息，列表显示时长卡片

#### Scenario: 频道/群组

- **WHEN** 发送带 `voice_duration_ms` 的单附件消息
- **THEN** 服务端返回 `type=voice` 与 `payload.duration_ms`

#### Scenario: 附件校验

- **WHEN** 语音消息附件数量不为 1
- **THEN** 返回 400，不创建消息

#### Scenario: 播放

- **WHEN** 用户点击语音卡片
- **THEN** 下载音频并本地播放

#### Scenario: 录音失败

- **WHEN** 麦克风权限缺失、没有声音或录音过短
- **THEN** 提示原因，不发送空消息

#### Scenario: 平台限制

- **WHEN** 非 macOS 用户点击录音
- **THEN** 提示当前平台不支持，不崩溃

#### Scenario: 持久化

- **WHEN** 客户端重启
- **THEN** 语音消息仍显示卡片与时长，可再次播放

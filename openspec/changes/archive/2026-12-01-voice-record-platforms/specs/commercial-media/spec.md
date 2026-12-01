# Spec Delta

## ADDED Requirements

### Requirement: 跨平台语音消息录制

语音消息录制与播放 SHALL 支持 macOS、Windows、Linux；录制输入 MUST 可按平台默认或环境变量覆盖。

#### Scenario: macOS 录制

- **WHEN** macOS 用户开始录音
- **THEN** 使用 avfoundation 默认输入

#### Scenario: Windows 录制

- **WHEN** Windows 用户开始录音
- **THEN** 使用 dshow 默认麦克风

#### Scenario: Linux 录制

- **WHEN** Linux 用户开始录音
- **THEN** 使用 PulseAudio default

#### Scenario: 设备覆盖

- **WHEN** 设置 `DGPUI_VOICE_INPUT="alsa|default"`
- **THEN** 录制使用指定格式与设备

#### Scenario: 非法覆盖

- **WHEN** 覆盖值缺少 `格式|设备`
- **THEN** 录制失败并提示配置格式

#### Scenario: 跨平台播放

- **WHEN** 播放语音消息
- **THEN** macOS 使用 afplay，Windows/Linux 使用 ffplay

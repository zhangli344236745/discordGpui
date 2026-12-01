# Spec Delta

## ADDED Requirements

### Requirement: 语音消息音质与时长

语音消息 SHALL 使用 Ogg Opus 编码，录制时应用基础降噪/增益，最长 10 分钟。

#### Scenario: 编码

- **WHEN** 用户录制并发送语音
- **THEN** 文件为 Ogg Opus 64kbps VBR，MIME 为 audio/ogg

#### Scenario: 降噪与增益

- **WHEN** 录制输入包含底噪或音量偏小
- **THEN** 应用高通/低通、afftdn 与 dynaudnorm

#### Scenario: 实时波形

- **WHEN** 录制中查看波形
- **THEN** PCM 电平同样来自处理后音频

#### Scenario: 10 分钟

- **WHEN** 用户持续录音
- **THEN** 最长 10 分钟，UI 显示 10:00 上限

#### Scenario: 兼容

- **WHEN** 服务端接收语音消息
- **THEN** 时长不超过 600000ms，按音频附件保存

# Spec Delta

## ADDED Requirements

### Requirement: 按键说话

语音频道 SHALL 支持按住 V 临时开麦。

#### Scenario: 按住说话

- **WHEN** 开启 PTT 且在语音频道按住 V
- **THEN** 麦克风临时开启

#### Scenario: 松开静音

- **WHEN** 松开 V
- **THEN** 麦克风立即静音

#### Scenario: 输入框聚焦

- **WHEN** 正在输入消息并按下 V
- **THEN** 不触发 PTT

#### Scenario: 开启 PTT

- **WHEN** 用户开启按键说话
- **THEN** 当前常开麦克风关闭，后续默认静音

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** PTT 开关保持上次状态

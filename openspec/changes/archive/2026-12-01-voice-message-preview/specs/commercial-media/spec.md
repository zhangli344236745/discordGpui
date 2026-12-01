# Spec Delta

## ADDED Requirements

### Requirement: 语音消息录制预览

客户端 SHALL 在录音时显示时长并允许取消；停止后 MUST 进入预览，用户确认后才发送；语音消息 SHOULD 携带波形。

#### Scenario: 录制计时

- **WHEN** 用户开始录音
- **THEN** 显示已录秒数，最长 5 分钟

#### Scenario: 取消录音

- **WHEN** 用户在录音中点击取消
- **THEN** 停止录音、删除临时文件，不发送

#### Scenario: 预览

- **WHEN** 用户停止录音
- **THEN** 显示时长、波形与试听/删除/发送按钮，不自动发送

#### Scenario: 删除预览

- **WHEN** 用户点击删除
- **THEN** 删除临时文件，退出预览

#### Scenario: 发送预览

- **WHEN** 用户点击发送
- **THEN** 上传并发送语音消息，列表显示波形卡片

#### Scenario: 波形持久化

- **WHEN** 语音消息发送成功
- **THEN** payload 包含 0–100 的波形段，重启后仍展示

#### Scenario: 旧消息兼容

- **WHEN** 语音消息没有波形
- **THEN** 卡片显示平直占位波形

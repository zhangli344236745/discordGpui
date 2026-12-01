# Spec Delta

## ADDED Requirements

### Requirement: 录制中的实时波形

录音时客户端 SHALL 根据实时 PCM 电平绘制波形；停止或取消后 MUST 清理。

#### Scenario: 实时反馈

- **WHEN** 用户开始录音并说话
- **THEN** 输入栏波形随音量变化，约每 0.2 秒更新

#### Scenario: 静音

- **WHEN** 输入无声音
- **THEN** 波形保持低电平，不阻塞录音

#### Scenario: 停止

- **WHEN** 用户停止录音
- **THEN** 实时波形清空，预览显示最终波形

#### Scenario: 取消

- **WHEN** 用户取消录音
- **THEN** 清空实时波形并删除临时文件

#### Scenario: 电平计算

- **WHEN** 对 16-bit PCM 计算电平
- **THEN** 结果在 0–100 之间，静音为 0

#### Scenario: 背压

- **WHEN** UI 消费慢于音频块
- **THEN** 丢弃旧电平而不是阻塞 ffmpeg

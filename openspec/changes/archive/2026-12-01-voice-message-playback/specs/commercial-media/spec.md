# Spec Delta

## ADDED Requirements

### Requirement: 语音消息播放控制

语音消息卡片 SHALL 支持播放/停止切换与进度显示；同一时间 MUST 只播放一条。

#### Scenario: 播放

- **WHEN** 用户点击语音卡片
- **THEN** 下载并播放，图标变为停止，波形随进度着色

#### Scenario: 停止

- **WHEN** 播放中再次点击
- **THEN** 立即停止子进程并复位波形

#### Scenario: 切换消息

- **WHEN** 播放中点击另一条语音
- **THEN** 停止旧语音并从新语音开始

#### Scenario: 播放完成

- **WHEN** 达到消息时长
- **THEN** 自动清空状态，图标恢复播放

#### Scenario: 无波形

- **WHEN** 旧消息缺少波形
- **THEN** 使用平直占位条显示进度

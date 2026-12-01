# Spec Delta

## ADDED Requirements

### Requirement: 语音消息暂停与续播

语音消息 SHALL 支持播放中暂停，并从暂停位置继续；同一时间 MUST 只播放一条。

#### Scenario: 暂停

- **WHEN** 播放中再次点击同一语音
- **THEN** 停止播放并保存当前位置，图标恢复为播放

#### Scenario: 继续

- **WHEN** 暂停后再次点击
- **THEN** 从保存位置继续播放

#### Scenario: 切换

- **WHEN** 播放或暂停中点击另一条语音
- **THEN** 停止旧语音并从新语音开头播放

#### Scenario: 自动结束

- **WHEN** 播放达到消息时长
- **THEN** 清空播放状态并复位波形

#### Scenario: 进度

- **WHEN** 播放中
- **THEN** 波形按当前位置着色，每 200ms 刷新

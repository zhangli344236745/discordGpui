# Spec Delta

## ADDED Requirements

### Requirement: 语音消息采样级定位

语音播放 SHALL 在拖动定位时按目标时间精确裁剪。

#### Scenario: 拖动到中间

- **WHEN** 用户把语音进度拖到 12.345 秒
- **THEN** 从该时间点开始播放，而非最近关键帧

#### Scenario: 裁剪成功

- **WHEN** ffmpeg 可用
- **THEN** 生成 Opus 临时片段并从片段开头播放

#### Scenario: 裁剪失败

- **WHEN** ffmpeg 不存在或执行失败
- **THEN** 回退到 ffplay 近似 seek，播放不中断

#### Scenario: 清理

- **WHEN** 片段播放结束或停止
- **THEN** 临时文件被删除

#### Scenario: 倍速

- **WHEN** 定位后保持 1.5× 播放
- **THEN** 片段仍按 atempo 变速播放

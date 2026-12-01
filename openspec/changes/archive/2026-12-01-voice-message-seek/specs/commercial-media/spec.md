# Spec Delta

## ADDED Requirements

### Requirement: 语音消息拖动定位

语音消息 SHALL 支持在波形区域拖动定位；播放中 MUST 从新位置继续，暂停中 MUST 更新恢复位置。

#### Scenario: 播放中拖动

- **WHEN** 用户拖动波形到中间位置
- **THEN** 停止当前播放并从对应位置继续

#### Scenario: 暂停中拖动

- **WHEN** 用户暂停后拖动波形
- **THEN** 更新保存位置，恢复时从新位置播放

#### Scenario: 边界

- **WHEN** 拖到最左或最右
- **THEN** 位置分别 clamp 到 0 与时长，不越界

#### Scenario: 非当前语音

- **WHEN** 拖动其他语音波形
- **THEN** 不影响当前播放状态

#### Scenario: 进度同步

- **WHEN** 拖动完成
- **THEN** 波形着色与时间显示立即更新

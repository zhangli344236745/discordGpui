# Spec Delta

## ADDED Requirements

### Requirement: 语音播放缓存

语音播放 SHALL 按 URL 缓存音频文件，后续定位与续播 MUST 优先复用缓存。

#### Scenario: 首次播放

- **WHEN** 用户首次播放语音
- **THEN** 下载音频并写入缓存后播放

#### Scenario: 拖动定位

- **WHEN** 用户在同一语音上拖动或续播
- **THEN** 直接使用缓存文件，不重新下载

#### Scenario: 不同语音

- **WHEN** 播放另一条语音
- **THEN** 使用各自 URL 对应的缓存文件

#### Scenario: 缓存缺失

- **WHEN** 缓存文件被系统清理
- **THEN** 自动重新下载并重建缓存

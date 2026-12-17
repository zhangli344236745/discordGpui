# Spec Delta

## ADDED Requirements

### Requirement: 语音播放音量与音板静音

客户端 SHALL 让输出音量影响语音消息播放，并提供音板独立音量与本机静音。

#### Scenario: 语音消息播放音量

- **WHEN** 输出音量为 0–100 时开始/恢复/变速/拖动播放语音消息
- **THEN** 播放进程使用对应音量参数

#### Scenario: 音板音量

- **WHEN** 本端或远端触发音板播放
- **THEN** 实际音量为 `output_volume × soundboard_volume / 100`（未静音时）

#### Scenario: 音板静音

- **WHEN** 用户开启本机音板静音
- **THEN** 新触发的本端/远端音板播放音量为 0，不影响其他声音

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 音板静音与音板音量保持上次设置

#### Scenario: 快捷控制

- **WHEN** 语音房间音板面板展开
- **THEN** 提供静音切换与 ±5 音量调整，并更新显示

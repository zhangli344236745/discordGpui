# Spec Delta

## ADDED Requirements

### Requirement: 语音记录持久化

系统 SHALL 将语音频道会话记录随账号快照保存，并在重启后恢复。

#### Scenario: 保存记录

- **WHEN** 用户离开或切换语音频道
- **THEN** 记录写入账号快照并落盘

#### Scenario: 重启恢复

- **WHEN** 客户端重新启动
- **THEN** 之前的语音记录仍可在对应频道查看

#### Scenario: 旧快照

- **WHEN** 快照中没有 `voice_history` 字段
- **THEN** 以空记录启动，不报错

#### Scenario: 上限

- **WHEN** 恢复的记录超过 30 条
- **THEN** 只保留最新 30 条

#### Scenario: 清空

- **WHEN** 用户清空当前频道记录
- **THEN** 下一次快照保存后不再包含这些记录

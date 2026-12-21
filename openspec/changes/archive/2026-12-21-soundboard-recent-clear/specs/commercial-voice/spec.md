# Spec Delta

## ADDED Requirements

### Requirement: 音板最近播放清空

客户端 SHALL 在音板面板提供清空最近播放记录的操作。

#### Scenario: 清空最近播放

- **WHEN** 用户在「最近播放」快捷区点击「清空」
- **THEN** 最近播放记录被清空并持久化，快捷区隐藏；再次播放音效后重新记录

# Spec Delta

## ADDED Requirements

### Requirement: 设置最近访问持久化

客户端 SHALL 在重启后保留最近访问的设置分类。

#### Scenario: 保存

- **WHEN** 退出或自动保存快照
- **THEN** 最近访问列表写入快照

#### Scenario: 恢复

- **WHEN** 重新启动
- **THEN** 恢复最近访问并截断为 4 个

#### Scenario: 旧快照

- **WHEN** 快照缺少字段
- **THEN** 使用空列表，不报错

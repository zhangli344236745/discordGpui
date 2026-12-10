# Spec Delta

## ADDED Requirements

### Requirement: 欢迎频道设置

客户端 SHALL 允许管理员选择入群欢迎频道。

#### Scenario: 选择频道

- **WHEN** 管理员打开服务器设置概览
- **THEN** 可选择关闭或前 6 个文字频道

#### Scenario: 保存

- **WHEN** 选择变化
- **THEN** 立即保存；失败回滚并提示

#### Scenario: 旧快照

- **WHEN** 载入不含该字段的旧快照
- **THEN** 默认关闭

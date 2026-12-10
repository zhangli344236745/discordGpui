# Spec Delta

## ADDED Requirements

### Requirement: 新成员通知开关

客户端 SHALL 允许服务器所有者控制新成员加入通知。

#### Scenario: 开关展示

- **WHEN** 打开服务器设置概览
- **THEN** 显示新成员通知启用/关闭选项

#### Scenario: 切换

- **WHEN** 所有者切换开关
- **THEN** 客户端立即保存；失败时回滚并提示

#### Scenario: 旧快照

- **WHEN** 载入不含该字段的旧快照
- **THEN** 默认开启

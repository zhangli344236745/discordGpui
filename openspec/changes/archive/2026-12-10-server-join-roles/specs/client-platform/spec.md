# Spec Delta

## ADDED Requirements

### Requirement: 自动角色设置

客户端 SHALL 允许管理员配置入群自动角色。

#### Scenario: 多选

- **WHEN** 打开服务器设置概览
- **THEN** 显示当前服务器非 @everyone 角色 Chip

#### Scenario: 切换

- **WHEN** 点击角色 Chip
- **THEN** 立即保存完整角色数组

#### Scenario: 失败

- **WHEN** 保存失败
- **THEN** 回滚并提示

#### Scenario: 旧快照

- **WHEN** 服务器缺少字段
- **THEN** 默认为空

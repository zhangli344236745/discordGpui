# Spec Delta

## ADDED Requirements

### Requirement: 自我角色入口

客户端 SHALL 提供管理员配置与成员领取自我角色的入口。

#### Scenario: 管理员配置

- **WHEN** 打开服务器设置概览
- **THEN** 可多选可自我分配角色

#### Scenario: 成员领取

- **WHEN** 打开服务器菜单
- **THEN** 显示自我角色 Chip 与已领取状态

#### Scenario: 切换

- **WHEN** 点击角色 Chip
- **THEN** 调用接口并刷新状态

#### Scenario: 失败

- **WHEN** 配置保存失败
- **THEN** 回滚并提示

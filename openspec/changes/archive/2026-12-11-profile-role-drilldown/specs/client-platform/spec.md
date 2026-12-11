# Spec Delta

## ADDED Requirements

### Requirement: 资料卡角色钻取

客户端 SHALL 允许从资料卡角色直接查看该角色成员。

#### Scenario: 点击角色

- **WHEN** 点击资料卡角色 Chip
- **THEN** 打开服务器设置成员页并应用角色筛选

#### Scenario: 视图切换

- **WHEN** 钻取完成
- **THEN** 资料卡关闭并处于服务器视图

#### Scenario: 角色不存在

- **WHEN** 角色筛选无成员
- **THEN** 成员页显示空状态

#### Scenario: 现有功能

- **WHEN** 进入成员页后
- **THEN** 搜索、排序与导出仍可用

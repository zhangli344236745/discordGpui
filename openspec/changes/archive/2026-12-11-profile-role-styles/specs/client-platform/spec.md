# Spec Delta

## ADDED Requirements

### Requirement: 资料卡角色样式

客户端 SHALL 使用角色定义颜色与图标展示资料卡角色。

#### Scenario: 已定义角色

- **WHEN** 角色存在于服务器角色表
- **THEN** Chip 使用该角色颜色

#### Scenario: 角色图标

- **WHEN** 角色有图标
- **THEN** Chip 显示图标与名称

#### Scenario: 未定义角色

- **WHEN** 找不到角色定义
- **THEN** 使用默认次要色与纯名称

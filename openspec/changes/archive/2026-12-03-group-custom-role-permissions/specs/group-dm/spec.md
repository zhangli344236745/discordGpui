# Spec Delta

## ADDED Requirements

### Requirement: 群组自定义角色权限位

群主 SHALL 能为自定义角色开启管理成员与修改资料权限；服务端 MUST 合并内置管理员与自定义角色权限执行校验。

#### Scenario: 自定义角色改资料

- **WHEN** 角色开启 `can_edit_info` 且成员持有该角色
- **THEN** 成员可改名与编辑公告

#### Scenario: 自定义角色管理成员

- **WHEN** 角色开启 `can_manage_members`
- **THEN** 成员可移除普通成员并添加成员

#### Scenario: 关闭权限

- **WHEN** 群主关闭对应权限位
- **THEN** 持角色成员的相关操作返回 404

#### Scenario: 内置管理员

- **WHEN** 成员是内置管理员
- **THEN** 仍按群组管理员权限开关判断

#### Scenario: 群主

- **WHEN** 群主操作
- **THEN** 始终不受自定义角色权限限制

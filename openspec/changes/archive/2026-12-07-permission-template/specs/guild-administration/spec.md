# Spec Delta

## ADDED Requirements

### Requirement: 跨服务器权限模板

管理员 SHALL 能导出与导入服务器权限配置。

#### Scenario: 导出模板

- **WHEN** 管理员导出权限模板
- **THEN** 返回角色、权限状态与频道覆盖

#### Scenario: 导入新角色

- **WHEN** 目标服务器不存在同名角色
- **THEN** 创建角色并应用权限

#### Scenario: 合并角色

- **WHEN** 目标服务器存在同名角色
- **THEN** 复用角色并更新权限

#### Scenario: 频道映射

- **WHEN** 模板引用目标服务器存在的频道名
- **THEN** 应用对应覆盖

#### Scenario: 幂等导入

- **WHEN** 重复导入同一模板
- **THEN** 不创建重复角色，权限保持一致

#### Scenario: 审计

- **WHEN** 导入完成
- **THEN** 记录权限差异并广播权限更新

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员导入或导出
- **THEN** 返回 403

# Spec Delta

## ADDED Requirements

### Requirement: 权限模板版本管理

服务器 SHALL 保存多个权限模板版本并可回滚。

#### Scenario: 保存版本

- **WHEN** 同名模板已存在 v1，再次保存
- **THEN** 创建 v2

#### Scenario: 列出版本

- **WHEN** 打开权限页
- **THEN** 按名称与版本倒序展示模板

#### Scenario: 应用版本

- **WHEN** 应用历史版本
- **THEN** 角色、权限与频道覆盖恢复为该快照

#### Scenario: 删除版本

- **WHEN** 删除模板版本
- **THEN** 该版本不再出现在列表

#### Scenario: 快照

- **WHEN** 保存时未传 template
- **THEN** 服务端自动导出当前权限为快照

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员保存或应用
- **THEN** 返回 403

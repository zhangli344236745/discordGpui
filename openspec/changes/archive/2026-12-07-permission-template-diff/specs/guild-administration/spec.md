# Spec Delta

## ADDED Requirements

### Requirement: 权限模板版本对比

权限页 SHALL 展示历史模板与当前权限的差异。

#### Scenario: 权限变化

- **WHEN** 模板为 allow、当前为 deny
- **THEN** 差异显示该角色与权限从 allow → deny

#### Scenario: 新增角色

- **WHEN** 当前存在模板没有的角色
- **THEN** 返回新增角色列表

#### Scenario: 缺失角色

- **WHEN** 模板存在但当前已删除的角色
- **THEN** 返回缺失角色列表

#### Scenario: 频道覆盖

- **WHEN** 频道覆盖状态不同
- **THEN** 返回频道名、角色、权限与前后状态

#### Scenario: 无差异

- **WHEN** 模板与当前一致
- **THEN** 客户端提示「模板与当前权限一致」

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员请求对比
- **THEN** 返回 403

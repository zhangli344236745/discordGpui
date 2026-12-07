# Spec Delta

## ADDED Requirements

### Requirement: 权限审计差异报告

系统 SHALL 记录并展示权限变更的结构化前后差异。

#### Scenario: 服务器矩阵变更

- **WHEN** 管理员把角色权限从继承改为允许
- **THEN** 记录 `before=inherit`、`after=allow`

#### Scenario: 频道覆盖变更

- **WHEN** 管理员修改频道覆盖
- **THEN** 记录 scope=channel、频道 id 与差异

#### Scenario: 批量频道覆盖

- **WHEN** 批量应用到多个频道
- **THEN** 每个有变化的频道各记录一条

#### Scenario: 查询

- **WHEN** 打开审核日志页
- **THEN** 返回最近权限差异，含操作者与频道名

#### Scenario: CSV 导出

- **WHEN** 请求差异 CSV
- **THEN** 每项差异一行，含角色、权限、前值与后值

#### Scenario: 权限

- **WHEN** 无 `MANAGE_ROLES` 的成员请求差异
- **THEN** 返回 403

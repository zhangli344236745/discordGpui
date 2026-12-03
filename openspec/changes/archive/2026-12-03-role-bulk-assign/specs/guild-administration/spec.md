# Spec Delta

## ADDED Requirements

### Requirement: 角色成员批量操作

管理员 SHALL 能一次给多个成员授予或移除同一个角色。

#### Scenario: 全部加入

- **WHEN** 管理员在角色详情点击「全部加入」
- **THEN** 所有未拥有该角色的成员被加入，已拥有的保持不变

#### Scenario: 全部移除

- **WHEN** 管理员点击「全部移除」
- **THEN** 所有拥有该角色的成员被移除

#### Scenario: 非法成员

- **WHEN** 请求包含非服务器成员
- **THEN** 返回 400，不修改任何成员

#### Scenario: 越权

- **WHEN** 无 `MANAGE_ROLES` 或角色高于操作者
- **THEN** 返回 403

#### Scenario: 刷新

- **WHEN** 批量操作成功
- **THEN** 客户端刷新成员与角色分组并提示结果

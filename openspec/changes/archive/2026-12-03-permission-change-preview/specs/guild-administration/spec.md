# Spec Delta

## ADDED Requirements

### Requirement: 频道权限变更预览

管理员 SHALL 能在保存频道覆盖前预览受影响成员与权限变化。

#### Scenario: 预览发送权限恢复

- **WHEN** 某角色当前被拒绝发送，拟议改为继承
- **THEN** 预览列出该角色成员，并显示发送消息「未授予 → 允许」

#### Scenario: 预览查看权限拒绝

- **WHEN** 拟议拒绝查看频道
- **THEN** 预览显示成员查看频道「允许 → 未授予」

#### Scenario: 无变化

- **WHEN** 拟议覆盖与现状一致
- **THEN** 返回空影响列表

#### Scenario: 本地修改

- **WHEN** 预览后修改任一权限
- **THEN** 旧预览被清除，需重新预览

#### Scenario: 越权

- **WHEN** 无 `MANAGE_CHANNELS` 的用户请求预览
- **THEN** 返回 403

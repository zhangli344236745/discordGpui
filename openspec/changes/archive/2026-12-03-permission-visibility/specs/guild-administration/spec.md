# Spec Delta

## ADDED Requirements

### Requirement: 权限键位与成员权限检查

客户端权限矩阵 MUST 使用与服务端一致的权限键；管理员 SHALL 能检查成员在当前频道的最终权限。

#### Scenario: 键位一致

- **WHEN** 客户端读取或写入角色权限矩阵
- **THEN** 13 项权限键与服务端 `ALL_PERMISSIONS` 完全一致

#### Scenario: 查看成员权限

- **WHEN** 管理员在成员菜单选择「查看频道权限」
- **THEN** 弹层显示角色来源与当前频道最终权限

#### Scenario: 频道覆盖生效

- **WHEN** 某角色在某频道被拒绝 `SEND_MESSAGES`
- **THEN** 权限检查结果不包含 `SEND_MESSAGES`

#### Scenario: 越权检查

- **WHEN** 无 `MANAGE_CHANNELS` 和 `MANAGE_ROLES` 的成员调用检查接口
- **THEN** 返回 403

#### Scenario: 非成员

- **WHEN** 目标用户不是服务器成员
- **THEN** 返回 404

# Spec Delta

## MODIFIED Requirements

### Requirement: 权限矩阵读写

系统 SHALL 提供角色 × 16 项权限的三态矩阵（`inherit/allow/deny`）。读取 MUST 只返回非 `inherit` 的项；写入 MUST 要求 `MANAGE_ROLES`（所有者短路），并拒绝未知权限名。

#### Scenario: 读取矩阵

- **WHEN** 管理员请求 `GET /servers/{id}/permissions`
- **THEN** 返回仅含显式 allow/deny 的角色-权限对，未出现的项视为 inherit

#### Scenario: 批量写入

- **WHEN** 管理员提交多项 allow/deny
- **THEN** 系统在一个事务内覆盖写并广播一次 `PERMISSIONS_UPDATE`

#### Scenario: 未知权限

- **WHEN** 请求体包含不在 16 项清单里的权限名
- **THEN** 系统返回 400 `VALIDATION_ERROR`，整个批次不落库

### Requirement: 权限键位与成员权限检查

客户端权限矩阵 MUST 使用与服务端一致的权限键；管理员 SHALL 能检查成员在当前频道的最终权限。

#### Scenario: 键位一致

- **WHEN** 客户端读取或写入角色权限矩阵
- **THEN** 16 项权限键（含 `MUTE_MEMBERS`、`DEAFEN_MEMBERS`、`MOVE_MEMBERS`）与服务端 `ALL_PERMISSIONS` 完全一致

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

### Requirement: 角色权限预设

权限页 SHALL 提供只读、成员、版主、管理员四个角色模板，套用后 MUST 批量保存当前角色的 16 项权限。

#### Scenario: 套用成员

- **WHEN** 管理员点击「成员」模板
- **THEN** 查看、邀请、发送、提及、语音连接与发言允许，管理类保持继承

#### Scenario: 套用版主

- **WHEN** 管理员点击「版主」模板
- **THEN** 在成员基础上允许管理消息、静音/Deafen/移动成员、移出与封禁成员

#### Scenario: 套用管理员

- **WHEN** 管理员点击「管理员」模板
- **THEN** 16 项权限全部允许

#### Scenario: 微调

- **WHEN** 套用模板后手动修改某项
- **THEN** 保存结果以微调后的状态为准

#### Scenario: 离线

- **WHEN** 客户端离线时套用模板
- **THEN** 只更新本地矩阵并提示未同步

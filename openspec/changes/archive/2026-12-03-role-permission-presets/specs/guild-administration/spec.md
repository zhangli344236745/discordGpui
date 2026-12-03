# Spec Delta

## ADDED Requirements

### Requirement: 角色权限预设

权限页 SHALL 提供只读、成员、版主、管理员四个角色模板，套用后 MUST 批量保存当前角色的 13 项权限。

#### Scenario: 套用成员

- **WHEN** 管理员点击「成员」模板
- **THEN** 查看、邀请、发送、提及、语音连接与发言允许，管理类保持继承

#### Scenario: 套用版主

- **WHEN** 管理员点击「版主」模板
- **THEN** 在成员基础上允许管理消息、移出与封禁成员

#### Scenario: 套用管理员

- **WHEN** 管理员点击「管理员」模板
- **THEN** 13 项权限全部允许

#### Scenario: 微调

- **WHEN** 套用模板后手动修改某项
- **THEN** 保存结果以微调后的状态为准

#### Scenario: 离线

- **WHEN** 客户端离线时套用模板
- **THEN** 只更新本地矩阵并提示未同步

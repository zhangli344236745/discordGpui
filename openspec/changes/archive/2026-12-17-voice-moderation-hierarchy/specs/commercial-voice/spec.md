# Spec Delta

## ADDED Requirements

### Requirement: 语音治理角色层级

系统 SHALL 在语音治理动作中校验操作者与目标成员的角色层级。

#### Scenario: 低角色不能操作高角色

- **WHEN** 非所有者操作者拥有语音治理权限，但最高角色位置不高于目标成员
- **THEN** `PATCH /voice/{room}/participants/{identity}` 返回 403，不修改目标状态

#### Scenario: 所有者可管理

- **WHEN** 服务器所有者对任意成员执行语音治理动作
- **THEN** 层级校验通过

#### Scenario: 操作自己

- **WHEN** 操作者对自己执行语音治理动作
- **THEN** 不因层级校验被拒绝

#### Scenario: 管理无角色成员

- **WHEN** 操作者拥有角色且目标成员没有显式角色
- **THEN** 层级校验通过（仍需对应权限位）

#### Scenario: 全部动作生效

- **WHEN** 层级校验失败
- **THEN** 静音、Deafen、关闭摄像头/共享、移出与移动均被拒绝

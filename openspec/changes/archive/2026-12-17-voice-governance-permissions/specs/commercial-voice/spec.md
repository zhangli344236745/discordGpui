# Spec Delta

## ADDED Requirements

### Requirement: 语音治理权限与服务器 Deafen

系统 SHALL 提供独立的静音成员与 Deafen 成员权限，并支持管理员对语音参与者执行服务器 Deafen。

#### Scenario: 独立权限

- **WHEN** 角色被授予 `MUTE_MEMBERS` 或 `DEAFEN_MEMBERS` 而未授予 `MANAGE_CHANNELS`
- **THEN** 该成员可分别执行对应的语音治理动作，仍不能移出参与者

#### Scenario: 旧权限兼容

- **WHEN** 管理员只有 `MANAGE_CHANNELS` 而没有新增权限
- **THEN** 仍可静音、关闭摄像头/共享、Deafen 与移出语音参与者

#### Scenario: 权限接口

- **WHEN** 客户端请求 `/channels/{id}/voice/permissions`
- **THEN** 返回有效的 `manage_channels`、`mute_members`、`deafen_members`

#### Scenario: 服务器 Deafen

- **WHEN** 管理员对参与者执行 `deafen`
- **THEN** 服务器把 `server_deaf` 设为 true 并广播；目标客户端强制静音全部远端声音且无法自行解除

#### Scenario: 解除服务器 Deafen

- **WHEN** 管理员执行 `undeafen`
- **THEN** 服务器把 `server_deaf` 设为 false 并广播；目标客户端恢复本地 Deafen 偏好对应的播放状态

#### Scenario: 本人状态上报

- **WHEN** 被服务器 Deafen 的成员通过 `PUT /voice/{room}/me` 上报 `deaf`
- **THEN** 仅更新本地 `deaf`，不会清除 `server_deaf`

#### Scenario: 权限按钮

- **WHEN** 客户端语音房间展示参与者列表
- **THEN** 只有具备对应有效权限的成员看到静音/关闭画面/Deafen/移出按钮与服务器 Deafen 状态

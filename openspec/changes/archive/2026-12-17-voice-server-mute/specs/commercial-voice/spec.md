# Spec Delta

## ADDED Requirements

### Requirement: 服务器静音强制状态

系统 SHALL 区分本地静音与管理员服务器静音，并强制服务器静音直到管理员解除。

#### Scenario: 管理员静音

- **WHEN** 有权限管理员执行 `action=mute`
- **THEN** 参与者 `server_muted=true` 且 `mic=false`，并广播最新参与者列表

#### Scenario: 管理员解除静音

- **WHEN** 有权限管理员执行 `action=unmute`
- **THEN** `server_muted=false`、`mic=true`，并广播最新参与者列表

#### Scenario: 本人不能自行解除

- **WHEN** 被服务器静音的成员通过 `PUT /voice/{room}/me` 上报 `mic=true` 或点击麦克风按钮
- **THEN** 服务端/客户端均保持强制静音，并提示需管理员解除

#### Scenario: 管理员解除后恢复本地偏好

- **WHEN** 管理员解除服务器静音
- **THEN** 客户端恢复本人本地麦克风偏好并同步服务端

#### Scenario: 本地静音与服务器静音正交

- **WHEN** 成员在服务器静音前本地已静音
- **THEN** 管理员解除服务器静音后仍保持本地静音

#### Scenario: 状态展示

- **WHEN** 参与者被服务器静音
- **THEN** 语音房间参与者行显示「服务器静音」，本人麦克风控件显示关闭状态
